extern crate proc_macro;
use anyhow::{Result, anyhow};
use convert_case::ccase;
use proc_macro::TokenStream;
use quote::quote;
use syn::FieldsNamed;

fn get_field_names_types(ast: &syn::DeriveInput) -> Result<(Vec<String>, Vec<syn::Type>)> {
    let fields = match &ast.data {
        syn::Data::Struct(strct) => &strct.fields,
        _ => {
            return Err(anyhow!["ERR"]);
        }
    };
    let (field_names, types): (Vec<String>, Vec<syn::Type>) = match fields {
        syn::Fields::Named(FieldsNamed { named, .. }) => {
            let field_names = named
                .iter()
                .map(|f| {
                    let name = &f.ident;
                    format!["{}", quote![#name]]
                })
                .collect();
            let field_types = named.iter().map(|f| f.ty.clone()).collect();
            (field_names, field_types)
        }
        _ => {
            return Err(anyhow!["ERR"]);
        }
    };
    Ok((field_names, types))
}
fn type_str_to_type(type_string: &str) -> proc_macro2::TokenStream {
    match type_string.trim().replace(" ", "").as_str() {
        "bool" => quote![bool],
        "i8" => quote![i8],
        "i16" => quote![i16],
        "i32" => quote![i32],
        "i64" => quote![i64],
        "f32" => quote![f32],
        "f64" => quote![f64],
        "u8" => quote![u8],
        "u16" => quote![u16],
        "u32" => quote![u32],
        "u64" => quote![u64],
        "&str" => quote![&str],
        "String" => quote![String],
        "&[u8]" => quote![&[u8]],
        "Vec<u8>" => quote![Vec<u8>],
        "PgU8" => quote![PgU8],
        "PgU16" => quote![PgU16],
        "PgU32" => quote![PgU32],
        "PgU64" => quote![PgU64],
        "PgU128" => quote![PgU128],
        "Value" => quote![Value],
        "()" => quote![()],
        "Option<bool>" => quote![Option<bool>],
        "Option<i8>" => quote![Option<i8>],
        "Option<i16>" => quote![Option<i16>],
        "Option<i32>" => quote![Option<i32>],
        "Option<i64>" => quote![Option<i64>],
        "Option<u8>" => quote![Option<u8>],
        "Option<u16>" => quote![Option<u16>],
        "Option<u32>" => quote![Option<u32>],
        "Option<u64>" => quote![Option<u64>],
        "Option<f32>" => quote![Option<f32>],
        "Option<f64>" => quote![Option<f64>],
        "Option<&str>" => quote![Option<&str>],
        "Option<String>" => quote![Option<String>],
        "Option<&[u8]>" => quote![Option<&[u8]>],
        "Option<Vec<u8>>" => quote![Option<Vec<u8>>],
        "Option<PgU8>" => quote![Option<PgU8>],
        "Option<PgU16>" => quote![Option<PgU16>],
        "Option<PgU32>" => quote![Option<PgU32>],
        "Option<PgU64>" => quote![Option<PgU64>],
        "Option<PgU128>" => quote![Option<PgU128>],
        "Option<()>" => quote![Option<()>],
        "Option<Value>" => quote![Option<Value>],
        _ => quote![],
    }
}

fn translate_types_pg(field_types: &Vec<syn::Type>) -> Vec<String> {
    let mut type_strings: Vec<String> = vec![];
    for t in field_types.iter() {
        let type_string = format!["{}", quote! {#t}];
        let type_s = type_string.trim().replace(" ", "");
        let ts = match type_s.as_str() {
            "bool" => "BOOL".to_string(),
            "i8" => "CHAR".to_string(),
            "i16" => "INT2".to_string(),
            "i32" => "INT4".to_string(),
            "i64" => "INT8".to_string(),
            "f32" => "FLOAT4".to_string(),
            "f64" => "FLOAT8".to_string(),
            "&str" => "TEXT".to_string(),
            "String" => "TEXT".to_string(),
            "&[u8]" => "BYTEA".to_string(),
            "Vec<u8>" => "BYTEA".to_string(),
            "u8" => "NUMERIC(3,0)".to_string(),
            "u16" => "NUMERIC(5,0)".to_string(),
            "u32" => "NUMERIC(10,0)".to_string(),
            "u64" => "NUMERIC(20,0)".to_string(),
            "u128" => "NUMERIC(39,0)".to_string(),
            "PgU8" => "NUMERIC(3,0)".to_string(),
            "PgU16" => "NUMERIC(5,0)".to_string(),
            "PgU32" => "NUMERIC(10,0)".to_string(),
            "PgU64" => "NUMERIC(20,0)".to_string(),
            "PgU128" => "NUMERIC(39,0)".to_string(),
            "Value" => "TEXT".to_string(),
            "()" => "VOID".to_string(),
            "Option<bool>" => "BOOL".to_string(),
            "Option<i8>" => "CHAR".to_string(),
            "Option<i16>" => "INT2".to_string(),
            "Option<i32>" => "INT4".to_string(),
            "Option<i64>" => "INT8".to_string(),
            "Option<f32>" => "FLOAT4".to_string(),
            "Option<f64>" => "FLOAT8".to_string(),
            "Option<&str>" => "TEXT".to_string(),
            "Option<String>" => "TEXT".to_string(),
            "Option<&[u8]>" => "BYTEA".to_string(),
            "Option<Vec<u8>>" => "BYTEA".to_string(),
            "Option<PgU8>" => "NUMERIC(3,0)".to_string(),
            "Option<PgU16>" => "NUMERIC(5,0)".to_string(),
            "Option<PgU32>" => "NUMERIC(10,0)".to_string(),
            "Option<PgU64>" => "NUMERIC(20,0)".to_string(),
            "Option<PgU128>" => "NUMERIC(39,0)".to_string(),
            "Option<()>" => "VOID".to_string(),
            "Option<Value>" => "TEXT".to_string(),
            _ => "TEXT".to_string(), //json lol
        };
        type_strings.push(ts);
    }
    type_strings
}
fn translate_types_sqlite(field_types: &Vec<syn::Type>) -> Vec<String> {
    let mut type_strings: Vec<String> = vec![];
    for t in field_types.iter() {
        let type_string = format!["{}", quote! {#t}];
        let ts = match type_string.trim().replace(" ", "").as_str() {
            "bool" => "BOOLEAN".to_string(),
            "i8" => "INTEGER".to_string(),
            "i16" => "INTEGER".to_string(),
            "i32" => "INTEGER".to_string(),
            "i64" => "INTEGER".to_string(),
            "f32" => "REAL".to_string(),
            "f64" => "REAL".to_string(),
            "&str" => "TEXT".to_string(),
            "String" => "TEXT".to_string(),
            "&[u8]" => "BLOB".to_string(),
            "Vec<u8>" => "BLOB".to_string(),
            "u8" => "INTEGER".to_string(),
            "u16" => "INTEGER".to_string(),
            "u32" => "INTEGER".to_string(),
            "u64" => "INTEGER".to_string(),
            "Value" => "TEXT".to_string(),
            "()" => "VOID".to_string(),
            "Option<bool>" => "BOOLEAN".to_string(),
            "Option<i8>" => "CHAR".to_string(),
            "Option<i16>" => "INTEGER".to_string(),
            "Option<i32>" => "INTEGER".to_string(),
            "Option<i64>" => "INTEGER".to_string(),
            "Option<f32>" => "REAL".to_string(),
            "Option<f64>" => "REAL".to_string(),
            "Option<&str>" => "TEXT".to_string(),
            "Option<String>" => "TEXT".to_string(),
            "Option<&[u8]>" => "BLOB".to_string(),
            "Option<Vec<u8>>" => "BLOB".to_string(),
            "Option<u8>" => "INTEGER".to_string(),
            "Option<u16>" => "INTEGER".to_string(),
            "Option<u32>" => "INTEGER".to_string(),
            "Option<u64>" => "INTEGER".to_string(),
            "Option<()>" => "VOID".to_string(),
            "Option<Value>" => "TEXT".to_string(),
            _ => "TEXT".to_string(), //json lol
        };
        type_strings.push(ts);
    }
    type_strings
}

fn get_valid_pg_types() -> Vec<&'static str> {
    vec![
        "bool",
        "i8",
        "i16",
        "i32",
        "i64",
        "f32",
        "f64",
        "&str",
        "String",
        "&[u8]",
        "Vec<u8>",
        "PgU8",
        "PgU16",
        "PgU32",
        "PgU64",
        "PgU128",
        "Value",
        "()",
        "Option<bool>",
        "Option<i8>",
        "Option<i16>",
        "Option<i32>",
        "Option<i64>",
        "Option<f32>",
        "Option<f64>",
        "Option<&str>",
        "Option<String>",
        "Option<&[u8]>",
        "Option<Vec<u8>>",
        "Option<PgU8>",
        "Option<PgU16>",
        "Option<PgU32>",
        "Option<PgU64>",
        "Option<PgU128>",
        "Option<()>",
        "Option<Value>",
    ]
}
fn get_valid_sqlite_types() -> Vec<&'static str> {
    vec![
        "bool",
        "i8",
        "i16",
        "i32",
        "i64",
        "f32",
        "f64",
        "&str",
        "String",
        "&[u8]",
        "Vec<u8>",
        "Value",
        "()",
        "Option<bool>",
        "Option<i8>",
        "Option<i16>",
        "Option<i32>",
        "Option<i64>",
        "Option<f32>",
        "Option<f64>",
        "Option<&str>",
        "Option<String>",
        "Option<&[u8]>",
        "Option<Vec<u8>>",
        "Option<()>",
        "Option<Value>",
    ]
}

fn generate_queries(
    name: &syn::Ident,
    field_names: &Vec<String>,
    field_types: &Vec<syn::Type>,
    postgres: bool,
) -> proc_macro2::TokenStream {
    let pascal_name = quote! {#name};
    let p_name = format!["{}", pascal_name];
    let snake_name = ccase![snake, &p_name];

    let type_strings = if postgres {
        translate_types_pg(&field_types)
    } else {
        translate_types_sqlite(&field_types)
    };

    let mut create_statement = String::default();
    let mut counter = 0;
    let mut types_eta = String::default();
    let mut types_ss = String::default();
    field_names
        .iter()
        .zip(type_strings)
        .for_each(|(name, stype)| {
            if counter < field_names.len() - 1 {
                create_statement.push_str(&format!["{} {},", name, stype]);
                types_ss.push_str(&stype);
                types_eta.push_str(&stype);
                types_ss.push_str(",");
                types_eta.push_str("@");
            } else {
                create_statement.push_str(&format!["{} {}", name, stype]);
                types_ss.push_str(&stype);
                types_eta.push_str(&stype);
            };
            counter += 1;
        });
    let mut push_bind_statement_no_id:Vec<proc_macro2::TokenStream>=vec![];
    field_names.iter().enumerate().for_each(|(no,field_name)|{
        if no!=0{
            let field_id=syn::Ident::new(field_name,proc_macro2::Span::call_site());
            if no<field_names.len()-1{
                push_bind_statement_no_id.push(
                    quote![.push_bind(&self.#field_id)]
                );
            }else{
                push_bind_statement_no_id.push(
                    quote![.push_bind(&self.#field_id);]
                );
            };
        };
    });

    let mut do_update_statement=String::default();
    field_names.iter().enumerate().for_each(|(no,field_name)|{
        if no!=0{
            if no<field_names.len()-1{
                let field_update=format!["{field_name}=EXCLUDED.{field_name},"];
                do_update_statement.push_str(
                    &field_update
                );
            }else{
                let field_update=format!["{field_name}=EXCLUDED.{field_name}"];
                do_update_statement.push_str(
                    &field_update
                );
            };
        };
    });

    let mut push_bind_statement:Vec<proc_macro2::TokenStream>=vec![];
    field_names.iter().enumerate().for_each(|(no,field_name)|{
        let field_id=syn::Ident::new(field_name,proc_macro2::Span::call_site());
        if no<field_names.len()-1{
            push_bind_statement.push(
                quote![.push_bind(&self.#field_id)]
            );
        }else{
            push_bind_statement.push(
                quote![.push_bind(&self.#field_id);]
            );
        };
    });
    let mut insert_statement_no_id = String::default();
    let mut counter = 0;
    field_names.iter().for_each(|name| {
        if counter!=0{
            if counter < field_names.len() - 1 {
                insert_statement_no_id.push_str(&format!["{},", name]);
            } else {
                insert_statement_no_id.push_str(&format!["{}", name]);
            };
        };
        counter += 1;
    });
    let first_field_name=field_names[0].to_string();

    let mut insert_statement = String::default();
    let mut counter = 0;
    field_names.iter().for_each(|name| {
        if counter < field_names.len() - 1 {
            insert_statement.push_str(&format!["{},", name]);
        } else {
            insert_statement.push_str(&format!["{}", name]);
        };
        counter += 1;
    });

    let sql_struct_name_string=&format!["{}_sql",snake_name];
    let sql_struct_name = syn::Ident::new(
        &format!["{}SQL", quote! {#name}],
        proc_macro2::Span::call_site(),
    );
    let generate = quote! {
        impl ToQuery<#name> for #name{
            const DEFAULT_TABLE_NAME: &str=#sql_struct_name_string;
            fn load_query(where_statement: &str, different_table:Option<&str>) -> String{
                if let Some(dt)=different_table{
                    format!["SELECT {} FROM {} WHERE {};" ,#insert_statement, dt, where_statement]
                }else{
                    format!["SELECT {} FROM {} WHERE {};" ,#insert_statement,#sql_struct_name_string, where_statement]
                }
            }
            fn delete_query(where_statement: &str, different_table:Option<&str>) -> String{
                if let Some(dt)=different_table{
                    format!["DELETE FROM {} WHERE {};" , dt, where_statement]
                }else{
                    format!["DELETE FROM {} WHERE {};" ,#sql_struct_name_string, where_statement]
                }
            }
            fn save_query(different_table:Option<&str>) -> String{
                if let Some(dt)=different_table{
                    format!["REPLACE INTO {} ({}) VALUES (",dt,#insert_statement]
                }else{
                    format!["REPLACE INTO {} ({}) VALUES (",#sql_struct_name_string, #insert_statement]
                }
            }
            fn save_query_no_id(different_table:Option<&str>) -> String{
                if let Some(dt)=different_table{
                    format!["INSERT INTO {} ({}) VALUES (",dt,#insert_statement_no_id]
                }else{
                    format!["INSERT INTO {} ({}) VALUES (",#sql_struct_name_string, #insert_statement_no_id]
                }
            }
            fn create_table_query(different_table:Option<&str>) ->String{
                if let Some(dt)=different_table{
                    format!["CREATE TABLE IF NOT EXISTS {} ({});",dt, #create_statement]
                }else{
                    format!["CREATE TABLE IF NOT EXISTS {} ({});",#sql_struct_name_string, #create_statement]
                }
            }
            fn col_names()->&'static str{
                #insert_statement
            }
            fn col_types()->&'static str{
                #types_ss
            }
            fn col_types_eta()->&'static str{
                #types_eta
            }
            fn creation_statement()->&'static str{
                #create_statement
            }
        }
        impl ToQuery<#sql_struct_name> for #sql_struct_name{
            const DEFAULT_TABLE_NAME: &str=#name::DEFAULT_TABLE_NAME;
            fn load_query(where_statement: &str, different_table:Option<&str>) -> String{
                #name::load_query(where_statement,different_table)
            }
            fn delete_query(where_statement: &str, different_table:Option<&str>) -> String{
                #name::delete_query(where_statement,different_table)
            }
            fn save_query(different_table:Option<&str>) -> String{
                #name::save_query(different_table)
            }
            fn save_query_no_id(different_table:Option<&str>) -> String{
                #name::save_query_no_id(different_table)
            }
            fn create_table_query(different_table:Option<&str>) ->String{
                #name::create_table_query(different_table)
            }
            fn col_names()->&'static str{
                #name::col_names()
            }
            fn col_types()->&'static str{
                #name::col_types()
            }
            fn col_types_eta()->&'static str{
                #name::col_types_eta()
            }
            fn creation_statement()->&'static str{
                #name::creation_statement()
            }
        }
        impl ToSQL<#sql_struct_name> for #sql_struct_name{
            async fn sqlx_insert_pg(&self,different_table:Option<&str>,pool:&Pool<Postgres>,skip_id:bool)->Result<()>{
                if skip_id{
                    let q = #name::save_query_no_id(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#push_bind_statement_no_id)*
                    separated.push_unseparated(")");
                    separated.push_unseparated(format!["ON CONFLICT ({})",#first_field_name]);
                    separated.push_unseparated("DO UPDATE SET");
                    separated.push_unseparated(#do_update_statement);
                    separated.push_unseparated(";");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_do_update statement:{}",query.sql()];
                    query.execute(pool).await?;
                }else{
                    let q = #name::save_query(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#push_bind_statement)*
                    separated.push_unseparated("); ");
                    let mut query = query_builder.build();
                    //tracing::debug!["sqlx_insert_pg: {}",query.sql()];
                    query.execute(pool).await?;
                };
                Ok(())
            }
        }
    };
    generate
}

fn transitional_pg(transitional_struct_types: &mut Vec<String>, ts: &str) {
    match ts {
        "u8" => transitional_struct_types.push("PgU8".to_string()),
        "u16" => transitional_struct_types.push("PgU16".to_string()),
        "u32" => transitional_struct_types.push("PgU32".to_string()),
        "u64" => transitional_struct_types.push("PgU64".to_string()),
        "u128" => transitional_struct_types.push("PgU128".to_string()),
        "Option<u8>" => transitional_struct_types.push("Option<PgU8>".to_string()),
        "Option<u16>" => transitional_struct_types.push("Option<PgU16>".to_string()),
        "Option<u32>" => transitional_struct_types.push("Option<PgU32>".to_string()),
        "Option<u64>" => transitional_struct_types.push("Option<PgU64>".to_string()),
        "Option<u128>" => transitional_struct_types.push("Option<PgU128>".to_string()),
        _ => {
            if ts.contains("Option") {
                transitional_struct_types.push("Option<Value>".to_string());
            } else {
                transitional_struct_types.push("Value".to_string());
            }
        }
    }
}
fn transitional_sqlite(transitional_struct_types: &mut Vec<String>, ts: &str) {
    match ts {
        "u8" => transitional_struct_types.push("i8".to_string()), // sqlx 0.8.6 doesn't have sqlite
        // uints...
        "u16" => transitional_struct_types.push("i16".to_string()),
        "u32" => transitional_struct_types.push("i32".to_string()),
        "u64" => transitional_struct_types.push("i64".to_string()),
        "Option<u8>" => transitional_struct_types.push("Option<i8>".to_string()),
        "Option<u16>" => transitional_struct_types.push("Option<i16>".to_string()),
        "Option<u32>" => transitional_struct_types.push("Option<i32>".to_string()),
        "Option<u64>" => transitional_struct_types.push("Option<i64>".to_string()),
        _ => {
            if ts.contains("Option") {
                transitional_struct_types.push("Option<Value>".to_string());
            } else {
                transitional_struct_types.push("Value".to_string());
            }
        }
    }
}

fn get_tst(types: &Vec<syn::Type>, postgres: bool) -> Vec<String> {
    let mut transitional_struct_types: Vec<String> = vec![];
    let valid_types = if postgres {
        get_valid_pg_types()
    } else {
        get_valid_sqlite_types()
    };
    for t in types.iter() {
        let type_string = format!["{}", quote! {#t}];
        let ts = type_string.trim().replace(" ", "").to_string();
        if valid_types.contains(&ts.as_str()) {
            transitional_struct_types.push(ts);
        } else {
            if postgres {
                transitional_pg(&mut transitional_struct_types, &ts)
            } else {
                transitional_sqlite(&mut transitional_struct_types, &ts)
            }
        };
    }
    transitional_struct_types
}

fn std_sft_pg(
    field_n: &syn::Ident,
    struct_to_derivation: &mut Vec<proc_macro2::TokenStream>,
    struct_from_derivation: &mut Vec<proc_macro2::TokenStream>,
    field_type_str: &str,
) {
    match field_type_str {
        "Option<u8>" => {
            struct_to_derivation.push(
                quote! {#field_n:if let Some(inp)=self.#field_n{Some(PgU8::from(inp))}else{None},},
            );
            struct_from_derivation.push(
                quote! {#field_n:if let Some(inp)=self.#field_n{Some(inp.to_uint())}else{None},},
            );
        }
        "Option<u16>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(PgU16::from(inp))}else{None},});
            struct_from_derivation.push(
                quote! {#field_n:if let Some(inp)=self.#field_n{Some(inp.to_uint())}else{None},},
            );
        }
        "Option<u32>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(PgU32::from(inp))}else{None},});
            struct_from_derivation.push(
                quote! {#field_n:if let Some(inp)=self.#field_n{Some(inp.to_uint())}else{None},},
            );
        }
        "Option<u64>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(PgU64::from(inp))}else{None},});
            struct_from_derivation.push(
                quote! {#field_n:if let Some(inp)=self.#field_n{Some(inp.to_uint())}else{None},},
            );
        }
        "Option<u128>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(PgU128::from(inp))}else{None},});
            struct_from_derivation.push(
                quote! {#field_n:if let Some(inp)=self.#field_n{Some(inp.to_uint())}else{None},},
            );
        }
        "u8" => {
            struct_to_derivation.push(quote! {#field_n:PgU8::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u16" => {
            struct_to_derivation.push(quote! {#field_n:PgU16::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u32" => {
            struct_to_derivation.push(quote! {#field_n:PgU32::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u64" => {
            struct_to_derivation.push(quote! {#field_n:PgU64::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u128" => {
            struct_to_derivation.push(quote! {#field_n:PgU128::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "Value" => {
            struct_to_derivation.push(quote! {#field_n:serde_json::to_value(self.#field_n).context(format!["field_name:{}",#field_n])?,});
            struct_from_derivation.push(quote! {#field_n:serde_json::from_value(self.#field_n).context(format!["field_name:{}",#field_n])?,});
        }
        "Opion<Value>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::to_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::from_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
        }
        _ => {
            if field_type_str.contains("Option") {
                struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::to_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
                struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::from_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            } else {
                struct_to_derivation.push(quote! {#field_n:serde_json::to_value(self.#field_n).context(format!["field_name:{}",#field_n])?,});
                struct_from_derivation
                    .push(quote! {#field_n:serde_json::from_value(self.#field_n).context(format!["field_name:{}",#field_n])?,});
            }
        }
    };
}
fn std_sft_sqlite(
    field_n: &syn::Ident,
    struct_to_derivation: &mut Vec<proc_macro2::TokenStream>,
    struct_from_derivation: &mut Vec<proc_macro2::TokenStream>,
    field_type_str: &str,
) {
    match field_type_str {
        "Option<u8>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(i8::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(u8::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
        }
        "Option<u16>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(i16::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(u16::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
        }
        "Option<u32>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(i32::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(u32::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
        }
        "Option<u64>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(i64::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(u64::try_from(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
        }
        "u8" => {
            struct_to_derivation.push(quote! {#field_n:i8::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
            struct_from_derivation.push(quote! {#field_n:u8::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
        }
        "u16" => {
            struct_to_derivation.push(quote! {#field_n:i16::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
            struct_from_derivation.push(quote! {#field_n:u16::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
        }
        "u32" => {
            struct_to_derivation.push(quote! {#field_n:i32::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
            struct_from_derivation.push(quote! {#field_n:u32::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
        }
        "u64" => {
            struct_to_derivation.push(quote! {#field_n:i64::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
            struct_from_derivation.push(quote! {#field_n:u64::try_from(input.#field_n).context(format!["field_name:{}",#field_n])?,});
        }
        "Value" => {
            struct_to_derivation.push(quote! {#field_n:serde_json::to_value(input.#field_n).context(format!["field_name:{}",#field_n])?,});
            struct_from_derivation.push(quote! {#field_n:serde_json::from_value(input.#field_n).context(format!["field_name:{}",#field_n])?,});
        }
        "Opion<Value>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(serde_json::to_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(serde_json::from_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
        }
        _ => {
            if field_type_str.contains("Option") {
                struct_to_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(serde_json::to_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
                struct_from_derivation.push(quote!{#field_n:if let Some(inp)=input.#field_n{Some(serde_json::from_value(inp).context(format!["field_name:{}",#field_n])?)}else{None},});
            } else {
                struct_to_derivation.push(quote! {#field_n:serde_json::to_value(input.#field_n).context(format!["field_name:{}",#field_n])?,});
                struct_from_derivation
                    .push(quote! {#field_n:serde_json::from_value(input.#field_n).context(format!["field_name:{}",#field_n])?,});
            }
        }
    };
}

fn std_sfd_sf(
    field_names: &Vec<String>,
    transitional_struct_types: &Vec<String>,
    types: &Vec<syn::Type>,
    postgres: bool,
) -> (
    Vec<proc_macro2::TokenStream>,
    Vec<proc_macro2::TokenStream>,
    Vec<proc_macro2::TokenStream>,
) {
    let mut struct_to_derivation: Vec<proc_macro2::TokenStream> = vec![];
    let mut struct_from_derivation: Vec<proc_macro2::TokenStream> = vec![];
    let mut struct_fields: Vec<proc_macro2::TokenStream> = vec![];
    let valid_types = if postgres {
        get_valid_pg_types()
    } else {
        get_valid_sqlite_types()
    };
    for ((field_name, field_type), field_ty_og_struct) in
        field_names.iter().zip(transitional_struct_types).zip(types)
    {
        let field_ty = type_str_to_type(field_type);
        let field_n = syn::Ident::new(field_name, proc_macro2::Span::call_site());
        struct_fields.push(quote! {#field_n:#field_ty,});
        let og_struct_field_type_str = format!["{}", quote! {#field_ty_og_struct}];
        let field_type_str = og_struct_field_type_str.trim().replace(" ", "");

        if valid_types.contains(&field_type_str.as_str()) {
            struct_to_derivation.push(quote! {#field_n: input.#field_n,});
            struct_from_derivation.push(quote! {#field_n: input.#field_n,});
        } else {
            if postgres {
                std_sft_pg(
                    &field_n,
                    &mut struct_to_derivation,
                    &mut struct_from_derivation,
                    &field_type_str,
                );
            } else {
                std_sft_sqlite(
                    &field_n,
                    &mut struct_to_derivation,
                    &mut struct_from_derivation,
                    &field_type_str,
                );
            }
        };
    }
    (struct_to_derivation, struct_from_derivation, struct_fields)
}

fn generate_imps(
    name: &syn::Ident,
    struct_to_derivation: Vec<proc_macro2::TokenStream>,
    struct_from_derivation: Vec<proc_macro2::TokenStream>,
    struct_fields: Vec<proc_macro2::TokenStream>,
    _postgres: bool,
) -> proc_macro2::TokenStream {
    let sql_struct_name = syn::Ident::new(
        &format!["{}SQL", quote! {#name}],
        proc_macro2::Span::call_site(),
    );
    let generate = quote! {
        #[derive(sqlx::Type,sqlx::FromRow,Clone,Debug)]
        pub struct #sql_struct_name{
            #(#struct_fields)*
        }
        impl #name{
            pub fn to_sql(self:#name) -> Result<#sql_struct_name>{
                Ok(#sql_struct_name{
                    #(#struct_to_derivation)*
                })
            }
        }
        impl #sql_struct_name{
            pub fn from_sql(self:#sql_struct_name) -> Result<#name>{
                Ok(#name{
                    #(#struct_from_derivation)*
                })
            }
        }
    };
    generate
}

#[proc_macro_derive(ToSQLxPG)]
pub fn derive_to_sqlx_pg(input: TokenStream) -> TokenStream {
    let ast: syn::DeriveInput = syn::parse(input).unwrap();
    let name = &ast.ident;
    let res = get_field_names_types(&ast);
    let (field_names, types) = match res {
        Ok(s) => s,
        Err(_e) => {
            return syn::Error::new_spanned(name, "SQlTable structs must have a field")
                .to_compile_error()
                .into();
        }
    };
    let transitional_struct_types = get_tst(&types, true);
    let (struct_to_derivation, struct_from_derivation, struct_fields) =
        std_sfd_sf(&field_names, &transitional_struct_types, &types, true);

    let to_query = generate_queries(name, &field_names, &types, true);
    let imps = generate_imps(
        &name,
        struct_to_derivation,
        struct_from_derivation,
        struct_fields,
        true,
    );
    let generate = quote! {
        #to_query
        #imps
    };
    //panic!("{}", generate.to_string());
    generate.into()
}
#[proc_macro_derive(ToSQLxSQLITE)]
pub fn derive_to_sqlx_sqlite(input: TokenStream) -> TokenStream {
    let ast: syn::DeriveInput = syn::parse(input).unwrap();
    let name = &ast.ident;
    let res = get_field_names_types(&ast);
    let (field_names, types) = match res {
        Ok(s) => s,
        Err(_e) => {
            return syn::Error::new_spanned(name, "SQlTable structs must have a field")
                .to_compile_error()
                .into();
        }
    };
    let transitional_struct_types = get_tst(&types, false);
    let (struct_to_derivation, struct_from_derivation, struct_fields) =
        std_sfd_sf(&field_names, &transitional_struct_types, &types, false);

    let to_query = generate_queries(name, &field_names, &types, false);
    let imps = generate_imps(
        &name,
        struct_to_derivation,
        struct_from_derivation,
        struct_fields,
        false,
    );
    let generate = quote! {
        #to_query
        #imps
    };
    //panic!("{}", generate.to_string());
    generate.into()
}
