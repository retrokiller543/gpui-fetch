use syn::spanned::Spanned;
use syn::{FnArg, Ident, Pat, PatType, ReturnType, Signature, Type};

/// A parameter that is part of the cache key.
pub struct KeyParam {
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
    pub keys: Vec<KeyParam>,
    pub output: Output,
}

impl QuerySignature {
    pub fn parse(sig: &Signature) -> syn::Result<Self> {
        let mut takes_async_app = false;
        let mut keys = Vec::new();

        validate_shape(sig)?;

        for (index, arg) in sig.inputs.iter().enumerate() {
            let typed = typed_arg(arg)?;

            if is_async_app_ref(&typed.ty) {
                if index != 0 {
                    return Err(syn::Error::new_spanned(
                        &typed.ty,
                        "`&mut AsyncApp` must be the first parameter of a #[query] function",
                    ));
                }

                takes_async_app = true;

                continue;
            }

            keys.push(key_param(typed)?);
        }

        Ok(Self {
            takes_async_app,
            keys,
            output: output(&sig.output),
        })
    }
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

fn key_param(typed: &PatType) -> syn::Result<KeyParam> {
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

    reject_non_key_type(&typed.ty)?;

    Ok(KeyParam {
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

fn reject_non_key_type(ty: &Type) -> syn::Result<()> {
    let message = match ty {
        Type::Reference(_) => {
            "query parameters are part of the cache key and must be owned; \
             use `String`, `SharedString` or `Arc<T>` instead of a reference"
        }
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
