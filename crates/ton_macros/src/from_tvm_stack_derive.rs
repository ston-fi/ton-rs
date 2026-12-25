use crate::attributes::{flag, parse_options, value};
use crate::utils::crate_name_or_panic;
use proc_macro2::TokenStream;
use quote::quote;

pub fn from_tvm_stack_derive_impl(input: proc_macro::TokenStream) -> TokenStream {
    let input = match syn::parse::<syn::DeriveInput>(input) {
        Ok(input) => input,
        Err(err) => return err.into_compile_error(),
    };
    let mut ensure_empty = false;
    let mut allow_extra = false;
    if let Err(err) = parse_options(&input.attrs, "from_tvm_stack", |meta| {
        if meta.path.is_ident("ensure_empty") {
            ensure_empty = flag(meta)?;
        } else if meta.path.is_ident("allow_extra") {
            allow_extra = flag(meta)?;
        } else {
            return Err(meta.error("expected `ensure_empty` or `allow_extra`"));
        }
        Ok(())
    }) {
        return err.into_compile_error();
    }

    let crate_path = crate_name_or_panic("ton");

    let name = input.ident;
    let fields = if let syn::Data::Struct(syn::DataStruct {
        fields: syn::Fields::Named(syn::FieldsNamed { ref named, .. }),
        ..
    }) = input.data
    {
        named
    } else {
        // Now macros only for ordinary structs with named fields, add more if needed
        unimplemented!("Now it is implemented only for ordinary structs with named fields")
    };

    let members_count = fields.len();
    let names = fields.clone().into_iter().map(|f| {
        let name = &f.ident;
        quote! {#name}
    });
    let mut assigns = Vec::with_capacity(fields.len());
    for field in fields.iter().rev() {
        let adapter = match field_adapter(field) {
            Ok(adapter) => adapter,
            Err(error) => return error.into_compile_error(),
        };
        let name = &field.ident;
        let ty = &field.ty;
        let value = if let Some(adapter) = adapter {
            quote! {
                {
                    let cell = <#crate_path::ton_core::cell::TonCell as
                        #crate_path::block_tlb::FromTVMStack>::from_stack(stack)?;
                    (#adapter).read(&mut cell.parser())?
                }
            }
        } else {
            quote! { #crate_path::block_tlb::FromTVMStack::from_stack(stack)? }
        };
        assigns.push(quote! { let #name: #ty = #value; });
    }

    let ensure_empty = if ensure_empty {
        quote! {stack.ensure_empty()?;}
    } else {
        quote! {}
    };
    let drop_extra = if allow_extra {
        quote! {
            while stack.len() > #members_count {
                let _ = stack.pop_checked()?;
            }
        }
    } else {
        quote! {}
    };

    let expanded = quote! {
        impl #crate_path::block_tlb::FromTVMStack for #name  {
            fn from_stack(stack: &mut #crate_path::block_tlb::TVMStack) -> #crate_path::errors::TonResult<Self> {
                #drop_extra

                #(#assigns)*

                #ensure_empty

                Ok(Self {
                    #(#names,) *
                })
            }
        }
    };

    // Hand the output tokens back to the compiler.
    expanded
}

fn field_adapter(field: &syn::Field) -> syn::Result<Option<syn::Expr>> {
    let mut adapter = None;
    parse_options(&field.attrs, "from_tvm_stack", |meta| {
        if !meta.path.is_ident("adapter") {
            return Err(meta.error("expected `adapter`"));
        }
        adapter = Some(value(meta)?);
        Ok(())
    })?;
    match adapter {
        // Accept the quoted expressions used by TLB field adapters as well.
        Some(syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        })) => value.parse::<syn::Expr>().map(Some),
        adapter => Ok(adapter),
    }
}

#[cfg(test)]
#[path = "tests/test_from_tvm_stack_derive.rs"]
mod tests;
