use crate::attributes::{parse_options, value};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DataStruct, Field, Fields, Index, LitInt, LitStr};

struct FieldInfo {
    ident: Option<syn::Ident>,
    position: usize,
    adapter: Option<TokenStream>,
}

pub(crate) fn tlb_derive_struct(
    ensure_empty: bool,
    data: &DataStruct,
) -> syn::Result<(TokenStream, TokenStream, TokenStream)> {
    let mut fields = Vec::with_capacity(data.fields.len());
    for (position, field) in data.fields.iter().enumerate() {
        fields.push(FieldInfo {
            ident: field.ident.clone(),
            position,
            adapter: field_adapter(field)?,
        });
    }

    Ok(if matches!(data.fields, Fields::Unnamed(_)) {
        derive_unnamed_struct(ensure_empty, &fields)
    } else {
        derive_named_struct(ensure_empty, &fields)
    })
}

fn field_adapter(field: &Field) -> syn::Result<Option<TokenStream>> {
    let mut bits_len = None;
    let mut adapter = None;
    parse_options(&field.attrs, "tlb", |meta| {
        if meta.path.is_ident("bits_len") {
            bits_len = Some(value::<LitInt>(meta)?.base10_parse::<u32>()?);
        } else if meta.path.is_ident("adapter") {
            adapter = Some(value::<LitStr>(meta)?);
        } else {
            return Err(meta.error("expected `bits_len` or `adapter`"));
        }
        Ok(())
    })?;
    if let Some(bits) = bits_len {
        let bits = proc_macro2::Literal::u32_unsuffixed(bits);
        let ty = &field.ty;
        return Ok(Some(quote!(ConstLen::<#ty>::new(#bits))));
    }
    adapter.map(|literal| literal.parse()).transpose()
}

fn derive_named_struct(ensure_empty: bool, fields: &[FieldInfo]) -> (TokenStream, TokenStream, TokenStream) {
    let mut read_tokens = Vec::with_capacity(fields.len());
    let mut init_tokens = Vec::with_capacity(fields.len());
    let mut write_tokens = Vec::with_capacity(fields.len());
    for field in fields {
        let ident = field.ident.as_ref().unwrap();
        if let Some(adapter_ident) = &field.adapter {
            read_tokens.push(quote!(let #ident = #adapter_ident.read(parser)?.into();));
            init_tokens.push(quote!(#ident,));
            write_tokens.push(quote!(#adapter_ident.write(builder, &self.#ident)?;));
            continue;
        } else {
            read_tokens.push(quote!(let #ident = TLB::read(parser)?;));
            init_tokens.push(quote!(#ident,));
            write_tokens.push(quote!(self.#ident.write(builder)?;));
        }
    }

    if ensure_empty {
        read_tokens.push(quote!(parser.ensure_empty()?;));
    }

    let read_impl_token = quote::quote! {
        #(#read_tokens)*
        Ok(Self {
            #(#init_tokens)*
        })
    };

    let write_impl_token = quote::quote! {
        #(#write_tokens)*
        Ok(())
    };
    (read_impl_token, write_impl_token, quote::quote! {})
}

fn derive_unnamed_struct(ensure_empty: bool, fields: &[FieldInfo]) -> (TokenStream, TokenStream, TokenStream) {
    let mut read_tokens = Vec::with_capacity(fields.len());
    let mut init_tokens = Vec::with_capacity(fields.len());
    let mut write_tokens = Vec::with_capacity(fields.len());
    for field in fields {
        let position = Index::from(field.position);
        let read_ident = format_ident!("field_{}", field.position);
        if let Some(adapter_ident) = &field.adapter {
            read_tokens.push(quote!(let #read_ident = #adapter_ident.read(parser)?;));
            init_tokens.push(quote!(#read_ident,));
            write_tokens.push(quote!(#adapter_ident.write(builder, &self.#position)?;));
            continue;
        } else {
            read_tokens.push(quote!(let #read_ident = TLB::read(parser)?;));
            init_tokens.push(quote!(#read_ident,));
            write_tokens.push(quote!(self.#position.write(builder)?;));
        }
    }

    if ensure_empty {
        read_tokens.push(quote!(parser.ensure_empty()?;));
    }

    let read_impl_token = quote::quote! {
        #(#read_tokens)*
        Ok(Self(
            #(#init_tokens)*
        ))
    };

    let write_impl_token = quote::quote! {
        #(#write_tokens)*
        Ok(())
    };
    (read_impl_token, write_impl_token, quote::quote! {})
}
