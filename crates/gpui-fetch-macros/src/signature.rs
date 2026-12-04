use syn::spanned::Spanned;
use syn::{Attribute, FnArg, Ident, Meta, Pat, PatType, ReturnType, Signature, Type};

/// The parameter attribute that reads a value from the `App` instead of the cache key.
pub const APP_ATTR: &str = "app";

/// A named, typed parameter of a `#[query]` function.
pub struct Param {
    pub ident: Ident,
    pub ty: Type,
}

/// What the function returns, as `Query::Output` and `Query::Error` need it.
pub enum Output {
    /// A `Result`-like type, split by `QueryResult`.
    Result(Type),
    /// Any other type, which cannot fail.
    Plain(Type),
}

/// The parts of a `#[query]` function's signature the expansion needs.
pub struct QuerySignature {
    pub takes_async_app: bool,
    /// Parameters that form the cache key, in declaration order.
    pub keys: Vec<Param>,
    /// `#[app]` parameters, read from the `App` when a fetch starts.
    pub app: Vec<Param>,
    /// Every parameter but `&mut AsyncApp`, in declaration order, as the function is called.
    pub args: Vec<Ident>,
    pub output: Output,
}

impl QuerySignature {
    pub fn parse(sig: &Signature) -> syn::Result<Self> {
        let mut takes_async_app = false;
        let mut keys = Vec::new();
        let mut app = Vec::new();
        let mut args = Vec::new();

        validate_shape(sig)?;

        for (index, arg) in sig.inputs.iter().enumerate() {
            let typed = typed_arg(arg)?;
            let from_app = app_attr(&typed.attrs)?;

            if is_async_app_ref(&typed.ty) {
                validate_async_app(typed, index, from_app)?;
                takes_async_app = true;

                continue;
            }

            let param = named_param(typed)?;

            args.push(param.ident.clone());

            if from_app {
                reject_borrowed(&param.ty, "`#[app]` parameters are moved into the fetch")?;
                app.push(param);
            } else {
                reject_non_key_type(&param.ty)?;
                keys.push(param);
            }
        }

        Ok(Self {
            takes_async_app,
            keys,
            app,
            args,
            output: output(&sig.output),
        })
    }
}

/// Returns whether the attributes mark an `#[app]` parameter, rejecting `#[app(...)]`.
pub fn app_attr(attrs: &[Attribute]) -> syn::Result<bool> {
    let Some(attr) = attrs.iter().find(|a| a.path().is_ident(APP_ATTR)) else {
        return Ok(false);
    };

    if !matches!(attr.meta, Meta::Path(_)) {
        return Err(syn::Error::new_spanned(attr, "`#[app]` takes no arguments"));
    }

    Ok(true)
}

fn validate_async_app(typed: &PatType, index: usize, from_app: bool) -> syn::Result<()> {
    if from_app {
        return Err(syn::Error::new_spanned(
            typed,
            "`&mut AsyncApp` is passed in by the query; it cannot be `#[app]`",
        ));
    }

    if index != 0 {
        return Err(syn::Error::new_spanned(
            &typed.ty,
            "`&mut AsyncApp` must be the first parameter of a #[query] function",
        ));
    }

    Ok(())
}

fn validate_shape(sig: &Signature) -> syn::Result<()> {
    if sig.asyncness.is_none() {
        return Err(syn::Error::new_spanned(
            sig.fn_token,
            "#[query] can only be applied to an `async fn`",
        ));
    }

    if !sig.generics.params.is_empty() || sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &sig.generics,
            "#[query] functions cannot be generic",
        ));
    }

    if let Some(variadic) = &sig.variadic {
        return Err(syn::Error::new_spanned(
            variadic,
            "#[query] functions cannot be variadic",
        ));
    }

    Ok(())
}

fn typed_arg(arg: &FnArg) -> syn::Result<&PatType> {
    match arg {
        FnArg::Typed(typed) => Ok(typed),
        FnArg::Receiver(receiver) => Err(syn::Error::new_spanned(
            receiver,
            "#[query] functions cannot take `self`; use a free function",
        )),
    }
}

fn named_param(typed: &PatType) -> syn::Result<Param> {
    let Pat::Ident(pat) = &*typed.pat else {
        return Err(syn::Error::new_spanned(
            &typed.pat,
            "#[query] parameters must be plain identifiers, not patterns",
        ));
    };

    if pat.by_ref.is_some() || pat.subpat.is_some() {
        return Err(syn::Error::new_spanned(
            pat,
            "#[query] parameters must be plain identifiers, not patterns",
        ));
    }

    Ok(Param {
        ident: pat.ident.clone(),
        ty: (*typed.ty).clone(),
    })
}

fn is_async_app_ref(ty: &Type) -> bool {
    let Type::Reference(reference) = ty else {
        return false;
    };

    reference.mutability.is_some()
        && matches!(&*reference.elem, Type::Path(path)
            if path.qself.is_none()
                && path.path.segments.last().is_some_and(|s| s.ident == "AsyncApp"))
}

fn reject_borrowed(ty: &Type, reason: &str) -> syn::Result<()> {
    if let Type::Reference(_) = ty {
        return Err(syn::Error::new(
            ty.span(),
            format!(
                "{reason} and must be owned; use an owned or `Arc` type instead of a reference"
            ),
        ));
    }

    Ok(())
}

fn reject_non_key_type(ty: &Type) -> syn::Result<()> {
    reject_borrowed(ty, "query parameters are part of the cache key")?;

    let message = match ty {
        Type::ImplTrait(_) => "`impl Trait` parameters cannot be part of a query key",
        Type::TraitObject(_) => "trait objects cannot be part of a query key",
        Type::Infer(_) => "query parameter types must be spelled out",
        _ => return Ok(()),
    };

    Err(syn::Error::new(ty.span(), message))
}

fn output(ret: &ReturnType) -> Output {
    let ReturnType::Type(_, ty) = ret else {
        return Output::Plain(syn::parse_quote!(()));
    };

    let is_result = matches!(&**ty, Type::Path(path)
        if path.qself.is_none()
            && path.path.segments.last().is_some_and(|s| s.ident == "Result"));

    if is_result {
        return Output::Result((**ty).clone());
    }

    Output::Plain((**ty).clone())
}
