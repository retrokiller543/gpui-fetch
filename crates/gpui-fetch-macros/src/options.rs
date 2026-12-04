use proc_macro2::TokenStream;
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Ident, Path, parse_quote};

const OPTIONS_HELP: &str =
    "expected `executor = Path`, `local`, `keep_alive`, `name = Ident` or `crate = path`";

/// Where a query's fetch future runs.
pub enum Execution {
    /// On an `Executor` implementation; the future must be `Send`.
    Executor(Path),
    /// On GPUI's foreground executor; the future may be `!Send`.
    Local,
}

/// The parsed arguments of `#[query(...)]`.
pub struct Options {
    pub execution: Option<Execution>,
    pub keep_alive: bool,
    pub name: Option<Ident>,
    pub krate: Path,
}

impl Options {
    pub fn parse(attr: TokenStream) -> syn::Result<Self> {
        let mut options = Self {
            execution: None,
            keep_alive: false,
            name: None,
            krate: parse_quote!(::gpui_fetch),
        };

        syn::meta::parser(|meta| options.parse_one(&meta)).parse2(attr)?;

        Ok(options)
    }

    fn parse_one(&mut self, meta: &ParseNestedMeta<'_>) -> syn::Result<()> {
        if meta.path.is_ident("executor") {
            return self.set_execution(meta, Execution::Executor(meta.value()?.parse()?));
        }

        if meta.path.is_ident("local") {
            return self.set_execution(meta, Execution::Local);
        }

        if meta.path.is_ident("keep_alive") {
            self.keep_alive = true;

            return Ok(());
        }

        if meta.path.is_ident("name") {
            self.name = Some(meta.value()?.parse()?);

            return Ok(());
        }

        if meta.path.is_ident("crate") {
            self.krate = meta.value()?.parse()?;

            return Ok(());
        }

        Err(meta.error(format!("unsupported #[query] option; {OPTIONS_HELP}")))
    }

    fn set_execution(
        &mut self,
        meta: &ParseNestedMeta<'_>,
        execution: Execution,
    ) -> syn::Result<()> {
        if self.execution.is_some() {
            return Err(meta.error("`executor` and `local` are mutually exclusive"));
        }

        self.execution = Some(execution);

        Ok(())
    }
}
