// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//
#![allow(clippy::needless_return)]

//! `iceyee_kit::ConstNew` 的实现.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::Data;
use syn::DeriveInput;
use syn::Error;
use syn::Fields;
use syn::Type;
use syn::parse_macro_input;
use syn::spanned::Spanned;

/// 为结构体生成无参数的 `pub const fn new()`.
///
/// 数字初始化为零, `bool` 为 `false`, `char` 为 `'\0'`, `String` 和 `Vec`
/// 调用对应的 `new()`, `Option` 为 `None`; 其他类型调用其 `const fn new()`.
#[proc_macro_derive(ConstNew)]
pub fn derive_const_new(input: TokenStream) -> TokenStream {
    let input: DeriveInput = parse_macro_input!(input);
    return expand(input)
        .unwrap_or_else(Error::into_compile_error)
        .into();
}

fn expand(input: DeriveInput) -> syn::Result<TokenStream2> {
    let data = match &input.data {
        Data::Struct(data) => data,
        _ => {
            return Err(Error::new(
                input.ident.span(),
                "ConstNew can only be derived for structs",
            ));
        }
    };
    let constructor = match &data.fields {
        Fields::Named(fields) => {
            let mut initializers = Vec::new();
            for field in &fields.named {
                let ident = field.ident.as_ref().expect("named field");
                let value = default_value(&field.ty)?;
                initializers.push(quote!(#ident: #value));
            }
            quote!(Self { #(#initializers,)* })
        }
        Fields::Unnamed(fields) => {
            let mut initializers = Vec::new();
            for field in &fields.unnamed {
                let value = default_value(&field.ty)?;
                initializers.push(value);
            }
            quote!(Self(#(#initializers,)*))
        }
        Fields::Unit => quote!(Self),
    };
    let ident = &input.ident;
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    return Ok(quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            pub const fn new() -> #ident #ty_generics {
                return #constructor;
            }
        }
    });
}

fn default_value(ty: &Type) -> syn::Result<TokenStream2> {
    if is_named_type(ty, "String") {
        return Ok(quote!(::std::string::String::new()));
    }
    if is_named_type(ty, "Vec") {
        return Ok(quote!(::std::vec::Vec::new()));
    }
    if is_named_type(ty, "Option") {
        return Ok(quote!(::core::option::Option::None));
    }
    if let Type::Path(type_path) = ty
        && type_path.qself.is_none()
        && type_path.path.segments.len() == 1
    {
        let ident = &type_path.path.segments[0].ident;
        match ident.to_string().as_str() {
            "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64"
            | "i128" | "isize" => return Ok(quote!(0)),
            "f32" | "f64" => return Ok(quote!(0.0)),
            "bool" => return Ok(quote!(false)),
            "char" => return Ok(quote!('\0')),
            _ => {}
        }
    }
    if matches!(ty, Type::Tuple(tuple) if tuple.elems.is_empty()) {
        return Ok(quote!(()));
    }
    if let Type::Reference(reference) = ty
        && reference.mutability.is_none()
        && is_named_type(&reference.elem, "str")
    {
        return Ok(quote!(""));
    }
    if matches!(
        ty,
        Type::Array(_) | Type::BareFn(_) | Type::Ptr(_) | Type::Reference(_)
    ) {
        return Err(Error::new(
            ty.span(),
            "ConstNew cannot construct this field type in a const function",
        ));
    }
    return Ok(quote!(<#ty>::new()));
}

fn is_named_type(ty: &Type, expected: &str) -> bool {
    if let Type::Path(type_path) = ty {
        return type_path.qself.is_none()
            && type_path
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == expected);
    }
    return false;
}
