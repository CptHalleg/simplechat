use proc_macro::TokenStream;
use quote::quote;
use syn::{
    DeriveInput, Ident, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

#[proc_macro_derive(PayloadIn)]
pub fn derive_payload_in(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let ident = input.ident;

    let expanded = quote!(impl PayloadIn for #ident {});

    TokenStream::from(expanded)
}

#[proc_macro_derive(PayloadOut)]
pub fn derive_payload_out(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let ident = input.ident;

    let expanded = quote!(impl PayloadOut for #ident {});

    TokenStream::from(expanded)
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::new();

    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                result.push('_');
            }
            result.extend(c.to_lowercase());
        } else {
            result.push(c);
        }
    }

    result
}

struct RouteInput {
    name: Ident,
    path: Ident,
}
impl Parse for RouteInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let path: Ident = input.parse()?;

        Ok(Self { name, path })
    }
}
#[proc_macro]
pub fn route(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as RouteInput);

    let name = input.name;
    let path = input.path;

    let expanded = quote!(
        pub struct #name {
            path: #path,
        }
        impl Route for #name {
            type Path = #path;
            fn new(path: Self::Path) -> Self {
                Self { path }
            }
            fn get_path(&self) -> &Self::Path {
                &self.path
            }
        }
    );

    TokenStream::from(expanded)
}

struct CaptureInput {
    name: Ident,
    prev: Ident,
    typ: Ident,
}
impl Parse for CaptureInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;

        input.parse::<Token![<]>()?;
        let typ: Ident = input.parse()?;
        input.parse::<Token![>]>()?;
        input.parse::<Token![:]>()?;
        let prev: Ident = input.parse()?;

        Ok(Self { name, prev, typ })
    }
}

#[proc_macro]
pub fn path_capture(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as CaptureInput);

    let name = input.name;
    let prev = input.prev;
    let typ = input.typ;

    let snake_name = to_snake_case(&name.to_string());

    let expanded = quote! {

        #[derive(Serialize, Deserialize)]
        pub struct #name {
            prev: #prev,
            value: #typ,
        }
        impl Path for #name {
            fn get_path_pattern() -> Vec<PatternSegmentInfo> {
                let info = PatternSegmentInfo::Capture(String::from(Self::NAME));
                let mut ret = vec![info];
                ret.extend(<Self as PathSegment>::Prev::get_path_pattern());
                ret
            }
            fn get_path(&self) -> Vec<SegmentInfo> {
                let info = SegmentInfo::Capture(self.value.to_string());
                let mut ret = vec![info];
                ret.extend(self.prev.get_path());
                ret
            }
            fn construct(map: &mut HashMap<String, String>) -> Result<Self, String> {
                match map.remove(Self::NAME){
                    Some(val) => {
                        match <Self as PathSegment>::Prev::construct(map){
                            Ok(prev) => {
                                let result = <Self as PathCapture>::Type::from_str(&val);
                                match result {
                                    Ok(parsed) => Ok(Self{prev, value: parsed}),
                                    Err(err) => Err(err.to_string()),
                                }
                            },
                            Err(err) => Err(err),
                        }
                    },
                    None => Err(format!("missing parameter {}", Self::NAME)),
                }
            }
        }
        impl PathSegment for #name {
            type Prev = #prev;
            fn get_prev(&self) -> &#prev {
                &self.prev
            }
        }
        impl PathCapture for #name {
            type Type = #typ;

            const NAME: &'static str = #snake_name;

            fn new(value: #typ, prev: #prev) -> Self {
                Self { value, prev }
            }
        }
    };

    TokenStream::from(expanded)
}

struct ConstInput {
    name: Ident,
    prev: Ident,
}
impl Parse for ConstInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let prev: Ident = input.parse()?;

        Ok(Self { name, prev })
    }
}

#[proc_macro]
pub fn path_constant(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ConstInput);

    let name = input.name;
    let prev = input.prev;
    let snake_name = to_snake_case(&name.to_string());

    let expanded = quote! {

        #[derive(Serialize, Deserialize)]
        pub struct #name {
            prev: #prev,
        }
        impl Path for #name {
            fn get_path_pattern() -> Vec<PatternSegmentInfo> {
                let info = PatternSegmentInfo::Constant(String::from(Self::VALUE));
                let mut ret = vec![info];
                ret.extend(<Self as PathSegment>::Prev::get_path_pattern());
                ret
            }
            fn get_path(&self) -> Vec<SegmentInfo> {
                let info = SegmentInfo::Constant(String::from(Self::VALUE));
                let mut ret = vec![info];
                ret.extend(self.prev.get_path());
                ret
            }
            fn construct(map: &mut HashMap<String, String>) -> Result<Self, String> {
                match <Self as PathSegment>::Prev::construct(map){
                    Ok(prev) => Ok(Self{prev}),
                    Err(err) => Err(err),
                }
            }
        }
        impl PathSegment for #name {
            type Prev = #prev;
            fn get_prev(&self) -> &#prev {
                &self.prev
            }
        }
        impl PathConstant for #name {
            const VALUE: &'static str = #snake_name;

            fn new(prev: #prev) -> Self {
                Self { prev }
            }
        }
    };

    TokenStream::from(expanded)
}
