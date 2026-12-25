use std::collections::HashSet;
use syn::meta::ParseNestedMeta;
use syn::parse::Parse;
use syn::{Attribute, LitBool, Result, Token, parenthesized, token};

/// Options may be spread across attributes, but each key can occur only once.
pub(crate) fn parse_options(
    attrs: &[Attribute],
    name: &str,
    mut parse: impl FnMut(ParseNestedMeta<'_>) -> Result<()>,
) -> Result<()> {
    let mut seen = HashSet::new();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident(name)) {
        if matches!(attr.meta, syn::Meta::Path(_)) {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            let key = meta.path.require_ident()?;
            if !seen.insert(key.clone()) {
                return Err(meta.error(format!("duplicate `{key}` option")));
            }
            parse(meta)
        })?;
    }
    Ok(())
}

/// Accept both `key = value` and the existing `key(value)` spelling.
pub(crate) fn value<T: Parse>(meta: ParseNestedMeta<'_>) -> Result<T> {
    if !meta.input.peek(token::Paren) {
        return meta.value()?.parse();
    }
    let content;
    parenthesized!(content in meta.input);
    let value = content.parse()?;
    content.parse::<Option<Token![,]>>()?;
    if !content.is_empty() {
        return Err(content.error("expected a single value"));
    }
    Ok(value)
}

pub(crate) fn flag(meta: ParseNestedMeta<'_>) -> Result<bool> {
    if meta.input.is_empty() || meta.input.peek(Token![,]) {
        return Ok(true);
    }
    Ok(value::<LitBool>(meta)?.value)
}
