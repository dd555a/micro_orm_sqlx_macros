extern crate proc_macro;
use anyhow::anyhow;
use convert_case::ccase;
use proc_macro::TokenStream;
use quote::quote;
use syn::FieldsNamed;

fn get_field_names_types(ast: &syn::DeriveInput) -> anyhow::Result<(Vec<String>, Vec<syn::Type>)> {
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
        "Uuid" => quote![Uuid],
        "Option<Uuid>" => quote![Option<Uuid>],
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
        "PgU8" => quote![sqlx_pg_uint::PgU8],
        "PgU16" => quote![sqlx_pg_uint::PgU16],
        "PgU32" => quote![sqlx_pg_uint::PgU32],
        "PgU64" => quote![sqlx_pg_uint::PgU64],
        "PgU128" => quote![sqlx_pg_uint::PgU128],
        "serde_json::Value" => quote![serde_json::Value],
        "&serde_json::Value" => quote![&serde_json::Value],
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
        "Option<PgU8>" => quote![Option<sqlx_pg_uint::PgU8>],
        "Option<PgU16>" => quote![Option<sqlx_pg_uint::PgU16>],
        "Option<PgU32>" => quote![Option<sqlx_pg_uint::PgU32>],
        "Option<PgU64>" => quote![Option<sqlx_pg_uint::PgU64>],
        "Option<PgU128>" => quote![Option<sqlx_pg_uint::PgU128>],
        "Option<()>" => quote![Option<()>],
        "Option<serde_json::Value>" => quote![Option<serde_json::Value>],
        "Option<&serde_json::Value>" => quote![Option<&serde_json::Value>],
        _ => quote![],
    }
}

fn translate_types_pg(field_types: &Vec<syn::Type>) -> Vec<&'static str> {
    let mut type_strings: Vec<&'static str> = vec![];
    for t in field_types.iter() {
        let type_string = format!["{}", quote! {#t}];
        let type_s = type_string.trim().replace(" ", "");
        let ts = match type_s.as_str() {
            "Uuid" => "uuid",
            "Option<Uuid>" => "uuid",
            "bool" => "BOOL",
            "i8" => "CHAR",
            "i16" => "INT2",
            "i32" => "INT4",
            "i64" => "INT8",
            "f32" => "FLOAT4",
            "f64" => "FLOAT8",
            "&str" => "TEXT",
            "String" => "TEXT",
            "&[u8]" => "BYTEA",
            "Vec<u8>" => "BYTEA",
            "u8" => "NUMERIC(3,0)",
            "u16" => "NUMERIC(5,0)",
            "u32" => "NUMERIC(10,0)",
            "u64" => "NUMERIC(20,0)",
            "u128" => "NUMERIC(39,0)",
            "PgU8" => "NUMERIC(3,0)",
            "PgU16" => "NUMERIC(5,0)",
            "PgU32" => "NUMERIC(10,0)",
            "PgU64" => "NUMERIC(20,0)",
            "PgU128" => "NUMERIC(39,0)",
            "serde_json::Value" => "JSONB",
            "&serde_json::Value" => "JSONB",
            "()" => "VOID",
            "Option<bool>" => "BOOL",
            "Option<i8>" => "CHAR",
            "Option<i16>" => "INT2",
            "Option<i32>" => "INT4",
            "Option<i64>" => "INT8",
            "Option<u8>" => "NUMERIC(3,0)",
            "Option<u16>" => "NUMERIC(5,0)",
            "Option<u32>" => "NUMERIC(10,0)",
            "Option<u64>" => "NUMERIC(20,0)",
            "Option<u128>" => "NUMERIC(39,0)",
            "Option<f32>" => "FLOAT4",
            "Option<f64>" => "FLOAT8",
            "Option<&str>" => "TEXT",
            "Option<String>" => "TEXT",
            "Option<&[u8]>" => "BYTEA",
            "Option<Vec<u8>>" => "BYTEA",
            "Option<PgU8>" => "NUMERIC(3,0)",
            "Option<PgU16>" => "NUMERIC(5,0)",
            "Option<PgU32>" => "NUMERIC(10,0)",
            "Option<PgU64>" => "NUMERIC(20,0)",
            "Option<PgU128>" => "NUMERIC(39,0)",
            "Option<()>" => "VOID",
            "Option<serde_json::Value>" => "JSONB",
            "Option<&serde_json::Value>" => "JSONB",
            _ => "JSONB", //json lol
        };
        type_strings.push(ts);
    }
    type_strings
}
fn translate_types_sqlite(field_types: &Vec<syn::Type>) -> Vec<&'static str> {
    let mut type_strings: Vec<&'static str> = vec![];
    for t in field_types.iter() {
        let type_string = format!["{}", quote! {#t}];
        let ts = match type_string.trim().replace(" ", "").as_str() {
            "Uuid" => "TEXT",
            "Option<Uuid>" => "TEXT",
            "bool" => "BOOLEAN",
            "i8" => "INTEGER",
            "i16" => "INTEGER",
            "i32" => "INTEGER",
            "i64" => "INTEGER",
            "f32" => "REAL",
            "f64" => "REAL",
            "&str" => "TEXT",
            "String" => "TEXT",
            "&[u8]" => "BLOB",
            "Vec<u8>" => "BLOB",
            "u8" => "INTEGER",
            "u16" => "INTEGER",
            "u32" => "INTEGER",
            "u64" => "INTEGER",
            "serde_json::Value" => "TEXT",
            "&serde_json::Value" => "TEXT",
            "()" => "VOID",
            "Option<bool>" => "BOOLEAN",
            "Option<i8>" => "CHAR",
            "Option<i16>" => "INTEGER",
            "Option<i32>" => "INTEGER",
            "Option<i64>" => "INTEGER",
            "Option<f32>" => "REAL",
            "Option<f64>" => "REAL",
            "Option<&str>" => "TEXT",
            "Option<String>" => "TEXT",
            "Option<&[u8]>" => "BLOB",
            "Option<Vec<u8>>" => "BLOB",
            "Option<u8>" => "INTEGER",
            "Option<u16>" => "INTEGER",
            "Option<u32>" => "INTEGER",
            "Option<u64>" => "INTEGER",
            "Option<()>" => "VOID",
            "Option<serde_json::Value>" => "TEXT",
            "Option<&serde_json::Value>" => "TEXT",
            _ => "TEXT", //json lol
        };
        type_strings.push(ts);
    }
    type_strings
}

fn get_valid_pg_types() -> Vec<&'static str> {
    vec![
        "Uuid",
        "Option<Uuid>",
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
        "serde_json::Value",
        "&serde_json::Value",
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
        "Option<serde_json::Value>",
        "Option<&serde_json::Value>",
    ]
}
fn get_valid_sqlite_types() -> Vec<&'static str> {
    vec![
        //"Uuid",
        //"Option<Uuid>",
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
        "serde_json::Value",
        "&serde_json::Value",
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
        "Option<serde_json::Value>",
        "Option<&serde_json::Value>",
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
    let mut types_eta = String::default();
    let mut types_ss = String::default();
    field_names
        .iter()
        .zip(type_strings)
        .enumerate()
        .for_each(|(counter, (name, stype))| {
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
        });
    let mut push_bind_statement_no_id: Vec<proc_macro2::TokenStream> = vec![];
    field_names.iter().enumerate().for_each(|(no, field_name)| {
        if no != 0 {
            let field_id = syn::Ident::new(field_name, proc_macro2::Span::call_site());
            let input = syn::Ident::new("input", proc_macro2::Span::call_site());
            if no < field_names.len() - 1 {
                push_bind_statement_no_id.push(quote![.push_bind(&#input.#field_id)]);
            } else {
                push_bind_statement_no_id.push(quote![.push_bind(&#input.#field_id);]);
            };
        };
    });

    let mut do_update_statement = String::default();
    field_names.iter().enumerate().for_each(|(no, field_name)| {
        if no != 0 {
            if no < field_names.len() - 1 {
                let field_update = format!["{field_name}=EXCLUDED.{field_name},"];
                do_update_statement.push_str(&field_update);
            } else {
                let field_update = format!["{field_name}=EXCLUDED.{field_name}"];
                do_update_statement.push_str(&field_update);
            };
        };
    });

    let mut push_bind_statement: Vec<proc_macro2::TokenStream> = vec![];
    field_names.iter().enumerate().for_each(|(no, field_name)| {
        let field_id = syn::Ident::new(field_name, proc_macro2::Span::call_site());
        let input = syn::Ident::new("input", proc_macro2::Span::call_site());
        if no < field_names.len() - 1 {
            push_bind_statement.push(quote![.push_bind(&#input.#field_id)]);
        } else {
            push_bind_statement.push(quote![.push_bind(&#input.#field_id);]);
        };
    });
    /*
    let mut ref_push_bind_statement: Vec<proc_macro2::TokenStream> = vec![];
    field_names.iter()
        .zip(type_strings)
        .enumerate()
        .for_each(|(no, (field_name,stype))| {
        let field_id = syn::Ident::new(field_name, proc_macro2::Span::call_site());

        let i = syn::Ident::new("i", proc_macro2::Span::call_site());
        if no != 0 {
            if no < field_names.len() - 1 {
                ref_push_bind_statement.push(std_sft_pg_ref(field_name,stype)]);
            } else {
                ref_push_bind_statement.push(std_sft_pg_ref(field_name,stype)]);
                ref_push_bind_statement.push(quote![;]);
            };
        } else {
            ref_push_bind_statement.push(quote![#i.std_sft_pg_ref(field_name,stype)]);
        };
    });
    * */
    let mut owned_push_bind_statement: Vec<proc_macro2::TokenStream> = vec![];
    field_names.iter().enumerate().for_each(|(no, field_name)| {
        let field_id = syn::Ident::new(field_name, proc_macro2::Span::call_site());
        let input = syn::Ident::new("input_struct", proc_macro2::Span::call_site());
        let i = syn::Ident::new("i", proc_macro2::Span::call_site());
        if no != 0 {
            if no < field_names.len() - 1 {
                owned_push_bind_statement.push(quote![.push_bind(#input.#field_id)]);
            } else {
                owned_push_bind_statement.push(quote![.push_bind(#input.#field_id);]);
            };
        } else {
            owned_push_bind_statement.push(quote![#i.push_bind(#input.#field_id)]);
        };
    });
    let mut insert_statement_no_id = String::default();
    field_names.iter().enumerate().for_each(|(counter, name)| {
        if counter != 0 {
            if counter < field_names.len() - 1 {
                insert_statement_no_id.push_str(&format!["{},", name]);
            } else {
                insert_statement_no_id.push_str(&format!["{}", name]);
            };
        };
    });
    let first_field_name = field_names[0].to_string();

    let mut insert_statement = String::default();
    field_names.iter().enumerate().for_each(|(counter, name)| {
        if counter < field_names.len() - 1 {
            insert_statement.push_str(&format!["{},", name]);
        } else {
            insert_statement.push_str(&format!["{}", name]);
        };
    });

    let sql_struct_name_string = &format!["{}_sql", snake_name];
    let sql_struct_name = syn::Ident::new(
        &format!["{}SQL", quote! {#name}],
        proc_macro2::Span::call_site(),
    );
    let select_all_statement = format!["SELECT * FROM {}", sql_struct_name_string];

    let no_params = field_names.len();
    let generate_toq = quote! {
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
                    format!["INSERT INTO {} ({}) VALUES (",dt,#insert_statement]
                }else{
                    format!["INSERT INTO {} ({}) VALUES (",#sql_struct_name_string, #insert_statement]
                }
            }
            fn save_query_sqlite(different_table:Option<&str>) -> String{
                if let Some(dt)=different_table{
                    format!["INSERT OR REPLACE INTO {} ({}) VALUES (",dt,#insert_statement]
                }else{
                    format!["INSERT OR REPLACE INTO {} ({}) VALUES (",#sql_struct_name_string, #insert_statement]
                }
            }
            fn save_sqlite(different_table:Option<&str>) -> String{
                if let Some(dt)=different_table{
                    format!["INSERT OR REPLACE INTO {} ({}) ",dt,#insert_statement]
                }else{
                    format!["INSERT OR REPLACE INTO {} ({}) ",#sql_struct_name_string, #insert_statement]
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
            fn select_all_statement()->&'static str{
                #select_all_statement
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
            fn save_sqlite(different_table:Option<&str>) -> String{
                #name::save_sqlite(different_table)
            }
            fn save_query_sqlite(different_table:Option<&str>) -> String{
                #name::save_sqlite(different_table)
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
            fn select_all_statement()->&'static str{
                #name::select_all_statement()
            }
        }
    };
    let generate_pg = quote! {
        impl ToSQLPG<#name> for #name{
            /*
            async fn ref_insert_pg(&self,different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Postgres>,skip_id:bool)->anyhow::Result<()>{
                if skip_id{
                    let q = #name::save_query_no_id(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#ref_push_bind_statement_no_id)*
                    separated.push_unseparated("); ");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_do_update statement:{}",query.sql()];
                    query.execute(pool).await?;
                }else{
                    let q = #name::save_query(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#ref_push_bind_statement)*
                    separated.push_unseparated(")");
                    separated.push_unseparated(format!["ON CONFLICT ({})",#first_field_name]);
                    separated.push_unseparated(" DO UPDATE SET \n");
                    separated.push_unseparated(#do_update_statement);
                    separated.push_unseparated(";");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_insert_pg: {}",query.sql()];
                    query.execute(pool).await?;
                };
                Ok(())
            }*/

            async fn insert_pg(self,different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Postgres>,skip_id:bool)->anyhow::Result<()>{
                let input=self.to_sql()?;
                if skip_id{
                    let q = #name::save_query_no_id(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#push_bind_statement_no_id)*
                    separated.push_unseparated("); ");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_do_update statement:{}",query.sql()];
                    query.execute(pool).await?;
                }else{
                    let q = #name::save_query(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#push_bind_statement)*
                    separated.push_unseparated(")");
                    separated.push_unseparated(format!["ON CONFLICT ({})",#first_field_name]);
                    separated.push_unseparated(" DO UPDATE SET \n");
                    separated.push_unseparated(#do_update_statement);
                    separated.push_unseparated(";");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_insert_pg: {}",query.sql()];
                    query.execute(pool).await?;
                };
                Ok(())
            }
            /*
            async fn slice_insert_pg(input:&[#name],different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Postgres>,skip_id:bool)->anyhow::Result<()>{
                let chunk_size=PG_BIND_LIMIT / #no_params;
                let q = #name::save_query(different_table);
                let chunked_input= input.as_chunks();
                for chunk in chunked_input.iter(){
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    query_builder.push_values(chunk, |mut i, input_struct| {
                        #(#ref_push_bind_statement)*
                    });
                    let mut separated=query_builder.separated(", ");
                    if skip_id{
                        separated.push_unseparated("); ");
                    }else{
                        separated.push_unseparated(")");
                        separated.push_unseparated(format!["ON CONFLICT ({})",#first_field_name]);
                        separated.push_unseparated(" DO UPDATE SET \n");
                        separated.push_unseparated(#ref_do_update_statement);
                        separated.push_unseparated(";");
                    };
                    let mut query = query_builder.build();
                    tracing::debug!["batch_insert_pg: {}",query.sql()];
                    query.execute(pool).await?;
                };
                Ok(())
            }
            * */
            async fn batch_insert_pg(input:Vec<#name>,different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Postgres>,skip_id:bool)->anyhow::Result<()>{
                let chunk_size=PG_BIND_LIMIT / #no_params;
                let q = #name::save_query(different_table);
                let chunked_input:Vec<Vec<#name>>= input.into_iter().chunks(chunk_size).into_iter().map(|c| c.collect()).collect();
                for chunk in chunked_input.into_iter(){
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let i:anyhow::Result<Vec<#sql_struct_name>>=chunk.into_iter().map(|i | {i.to_sql()}).collect();
                    let inp=i?;
                    query_builder.push_values(inp, |mut i, input_struct| {
                        #(#owned_push_bind_statement)*
                    });
                    let mut separated=query_builder.separated(", ");
                    if skip_id{
                        separated.push_unseparated("); ");
                    }else{
                        separated.push_unseparated(")");
                        separated.push_unseparated(format!["ON CONFLICT ({})",#first_field_name]);
                        separated.push_unseparated(" DO UPDATE SET \n");
                        separated.push_unseparated(#do_update_statement);
                        separated.push_unseparated(";");
                    };
                    let mut query = query_builder.build();
                    tracing::debug!["batch_insert_pg: {}, chunk_size: {}",query.sql(),chunk_size];
                    query.execute(pool).await?;
                };
                Ok(())
            }
            async fn load_one_pg(where_statement:&str,different_table: Option<&str>,pool:&sqlx::Pool<sqlx::Postgres>)->anyhow::Result<#name>{
                let sql_tran=#sql_struct_name::load_one_sql(where_statement,different_table,pool).await?;
                Ok(sql_tran.from_sql()?)
            }
            //without where statement load all
            async fn batch_load_pg(where_statement:Option<&str>,different_table: Option<&str>,pool:&sqlx::Pool<sqlx::Postgres>)->anyhow::Result<Vec<#name>>{
                let sql_trans:Vec<#sql_struct_name>=#sql_struct_name::iter_load(where_statement,different_table,pool).await?;
                let s:anyhow::Result<Vec<#name>>=sql_trans.into_iter().map(|s| {s.from_sql()}).collect();
                let ss=s?;
                Ok(ss)
            }
            async fn delete_pg(where_statement:&str,different_table: Option<&str>,pool:&sqlx::Pool<sqlx::Postgres>)->anyhow::Result<()>{
                #sql_struct_name::delete_sql(where_statement,different_table,pool).await?;
                Ok(())
            }
            fn stream_pg<'a>(q:&'a str,pool:&'a sqlx::Pool<sqlx::Postgres>)->impl futures::prelude::Stream<Item = anyhow::Result<#name>> +'a {
                sqlx::query_as::<_, #sql_struct_name>(&q)
                    .fetch(pool)
                    .map(|sql_tran|{
                        match sql_tran{
                            Ok(sql_t)=>{
                                sql_t.from_sql()
                            }
                            Err(e)=>{
                                Err(anyhow::anyhow!["{}",e])
                            }
                        }
                    })
            }
        }
    };
    let generate_sqlite = quote! {
        impl ToSQLITE<#name> for #name{
            /*
            async fn ref_insert_sqlite(&self,different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Sqlite>,skip_id:bool)->anyhow::Result<()>{
                let input=self.to_sql()?;
                if skip_id{
                    let q = #name::save_query_no_id(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#ref_push_bind_statement_no_id)*
                    separated.push_unseparated("); ");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_sqlite statement no_id:{}",query.sql()];
                    query.execute(pool).await?;
                }else{
                    let q = #name::save_sqlite(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#ref_push_bind_statement)*
                    separated.push_unseparated("); ");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_sqlite statement id: {}",query.sql()];
                    query.execute(pool).await?;
                };
                Ok(())
            }
            * */
            async fn insert_sqlite(self,different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Sqlite>,skip_id:bool)->anyhow::Result<()>{
                let input=self.to_sql()?;
                if skip_id{
                    let q = #name::save_query_no_id(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#push_bind_statement_no_id)*
                    separated.push_unseparated("); ");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_sqlite statement no_id:{}",query.sql()];
                    query.execute(pool).await?;
                }else{
                    let q = #name::save_query_sqlite(different_table);
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let mut separated=query_builder.separated(", ");
                    separated #(#push_bind_statement)*
                    separated.push_unseparated("); ");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlx_sqlite statement id: {}",query.sql()];
                    query.execute(pool).await?;
                };
                Ok(())
            }
            /*
            async fn slice_insert_sqlite(input:&[#name],different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Sqlite>,skip_id:bool)->anyhow::Result<()>{
                let chunk_size=PG_BIND_LIMIT / #no_params;
                let q = #name::save_query(different_table);
                let chunked_input= input.as_chunks(chunk_size);
                for chunk in chunked_input.iter(){
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    query_builder.push_values(chunk, |mut i, input_struct| {
                        #(#ref_push_bind_statement)*
                    });
                    let mut separated=query_builder.separated(", ");
                    separated.push_unseparated(";");
                    let mut query = query_builder.build();
                    tracing::debug!["batch_insert_sqlite: {}",query.sql()];
                    query.execute(pool).await?;
                };
                Ok(())
            }
            * */
            async fn batch_insert_sqlite(input:Vec<#name>,different_table:Option<&str>,pool:&sqlx::Pool<sqlx::Sqlite>,skip_id:bool)->anyhow::Result<()>{
                let np=#no_params;
                let sqlite_limit=PG_BIND_LIMIT/2;
                let chunk_size=sqlite_limit/ np;
                let q = #name::save_sqlite(different_table);
                let chunked_input:Vec<Vec<#name>>= input.into_iter().chunks(chunk_size).into_iter().map(|c| c.collect()).collect();
                for chunk in chunked_input.into_iter(){
                    let mut query_builder = sqlx::QueryBuilder::new(&q);
                    let i:anyhow::Result<Vec<#sql_struct_name>>=chunk.into_iter().map(|i | {i.to_sql()}).collect();
                    let inp=i?;
                    query_builder.push_values(inp, |mut i, input_struct| {
                        #(#owned_push_bind_statement)*
                    });
                    let mut separated=query_builder.separated(", ");
                    separated.push_unseparated(";");
                    let mut query = query_builder.build();
                    tracing::debug!["sqlite_limit: {sqlite_limit} batch_insert_sqlite: {} chunk_size: {chunk_size} pg_bind_limit:{} no_params:{np}",query.sql(),PG_BIND_LIMIT];
                    query.execute(pool).await?;
                };
                Ok(())
            }
            async fn load_one_sqlite(where_statement:&str,different_table: Option<&str>,pool:&sqlx::Pool<sqlx::Sqlite>)->anyhow::Result<#name>{
                let q = #name::load_query(where_statement, different_table);
                tracing::debug!["load_one_sqlite query: {q}"];
                let t:#sql_struct_name = sqlx::query_as(&q).fetch_one(pool).await?;
                Ok(t.from_sql()?)
            }
            //without where statement load all
            async fn batch_load_sqlite(where_statement:Option<&str>,different_table: Option<&str>,pool:&sqlx::Pool<sqlx::Sqlite>)->anyhow::Result<Vec<#name>>{
                let q = if let Some(ws)=where_statement{
                    #name::load_query(ws, different_table)
                }else{
                    if let Some(dt)=different_table{
                        format!["SELECT * FROM {}",dt]
                    }else{
                        format!["SELECT * FROM {}",#sql_struct_name::DEFAULT_TABLE_NAME]
                    }
                };
                let sql_trans: Vec<#sql_struct_name> = sqlx::query_as(&q).fetch_all(pool).await?;
                let s:anyhow::Result<Vec<#name>>=sql_trans.into_iter().map(|s| {s.from_sql()}).collect();
                let ss=s?;
                Ok(ss)
            }
            async fn delete_sqlite(where_statement:&str,different_table: Option<&str>,pool:&sqlx::Pool<sqlx::Sqlite>)->anyhow::Result<()>{
                let q = #sql_struct_name::delete_query(where_statement, different_table);
                let _ = sqlx::query(&q).execute(pool).await?;
                Ok(())
            }
            fn stream_sqlite<'a>(q:&'a str,pool:&'a sqlx::Pool<sqlx::Sqlite>)->impl futures::prelude::Stream<Item = anyhow::Result<#name>> +'a {
                sqlx::query_as::<_, #sql_struct_name>(&q)
                    .fetch(pool)
                    .map(|sql_tran|{
                        match sql_tran{
                            Ok(sql_t)=>{
                                sql_t.from_sql()
                            }
                            Err(e)=>{
                                Err(anyhow::anyhow!["{}",e])
                            }
                        }
                    })
            }
            /*
            * */
        }
    };
    let generate = if postgres {
        quote! {
            #generate_toq
            #generate_pg
        }
    } else {
        quote! {
            #generate_toq
            #generate_sqlite
        }
    };
    generate
}

fn transitional_pg(transitional_struct_types: &mut Vec<&'static str>, ts: &str) {
    match ts {
        "u8" => transitional_struct_types.push("PgU8"),
        "u16" => transitional_struct_types.push("PgU16"),
        "u32" => transitional_struct_types.push("PgU32"),
        "u64" => transitional_struct_types.push("PgU64"),
        "u128" => transitional_struct_types.push("PgU128"),
        "Option<u8>" => transitional_struct_types.push("Option<PgU8>"),
        "Option<u16>" => transitional_struct_types.push("Option<PgU16>"),
        "Option<u32>" => transitional_struct_types.push("Option<PgU32>"),
        "Option<u64>" => transitional_struct_types.push("Option<PgU64>"),
        "Option<u128>" => transitional_struct_types.push("Option<PgU128>"),
        _ => {
            if ts.contains("Option") {
                transitional_struct_types.push("Option<serde_json::Value>");
            } else {
                transitional_struct_types.push("serde_json::Value");
            }
        }
    }
}
fn transitional_sqlite(transitional_struct_types: &mut Vec<&'static str>, ts: &str) {
    match ts {
        "Uuid" => transitional_struct_types.push("String"), // sqlx 0.8.6 doesn't have sqlite
        "u8" => transitional_struct_types.push("i8"),       // sqlx 0.8.6 doesn't have sqlite
        // uints...
        "u16" => transitional_struct_types.push("i16"),
        "u32" => transitional_struct_types.push("i32"),
        "u64" => transitional_struct_types.push("i64"),
        "Option<u8>" => transitional_struct_types.push("Option<i8>"),
        "Option<u16>" => transitional_struct_types.push("Option<i16>"),
        "Option<u32>" => transitional_struct_types.push("Option<i32>"),
        "Option<u64>" => transitional_struct_types.push("Option<i64>"),
        "Option<Uuid>" => transitional_struct_types.push("Option<String>"),
        _ => {
            if ts.contains("Option") {
                transitional_struct_types.push("Option<serde_json::Value>");
            } else {
                transitional_struct_types.push("serde_json::Value");
            }
        }
    }
}
/*
fn get_tst_ref(types: &Vec<syn::Type>, postgres: bool) -> Vec<&'static str> {
    let mut transitional_struct_types: Vec<&'static str> = vec![];
    let valid_types = if postgres {
        get_valid_pg_types()
    } else {
        get_valid_sqlite_types()
    };
    for t in types.iter() {
        let type_string = format!["{}", quote! {#t}];
        let ts = type_string.trim().replace(" ", "").to_string();
        let mut valid = false;
        for vt in valid_types.iter() {
            if vt == &ts.as_str() {
                valid = true;
                transitional_struct_types.push(&vt);
            };
        }
        if !valid {
            if postgres {
                transitional_pg(&mut transitional_struct_types, &ts)
            } else {
                transitional_sqlite(&mut transitional_struct_types, &ts)
            }
        };
    }
    transitional_struct_types
}
*/

fn get_tst(types: &Vec<syn::Type>, postgres: bool) -> Vec<&'static str> {
    let mut transitional_struct_types: Vec<&'static str> = vec![];
    let valid_types = if postgres {
        get_valid_pg_types()
    } else {
        get_valid_sqlite_types()
    };
    for t in types.iter() {
        let type_string = format!["{}", quote! {#t}];
        let ts = type_string.trim().replace(" ", "").to_string();
        let mut valid = false;
        for vt in valid_types.iter() {
            if vt == &ts.as_str() {
                valid = true;
                transitional_struct_types.push(&vt);
            };
        }
        if !valid {
            if postgres {
                transitional_pg(&mut transitional_struct_types, &ts)
            } else {
                transitional_sqlite(&mut transitional_struct_types, &ts)
            }
        };
    }
    transitional_struct_types
}
/*
fn std_sft_pg_ref(
    field_n:syn::Ident,
    field_type_str: &str,
)-> proc_macro2::TokenStream {
    let field_n_str = field_n.to_string();
    match field_type_str {
        "Option<u8>" => {
                quote! {.#field_n.map(|x| {sqlx_pg_uint::PgU8::from(x)}),}
        }
        "Option<u16>" => {
                quote! {.#field_n:&self.#field_n.map(|x| {sqlx_pg_uint::PgU16::from(x)}),}
        }
        "Option<u32>" => {
                quote! {.#field_n:&self.#field_n.map(|x| {sqlx_pg_uint::PgU32::from(x)}),}
        }
        "Option<u64>" => {
                quote! {.#field_n:&self.#field_n.map(|x| {sqlx_pg_uint::PgU64::from(x)}),}
        }
        "Option<u128>" => {
                quote! {.#field_n:&self.#field_n.map(|x| {sqlx_pg_uint::PgU128::from(x)}),}
        }
        "u8" => {
            quote! {.#field_n:sqlx_pg_uint::PgU8::from(&self.#field_n),}
        }
        "u16" => {
            quote! {.#field_n:sqlx_pg_uint::PgU16::from(&self.#field_n),}
        }
        "u32" => {
            quote! {.#field_n:sqlx_pg_uint::PgU32::from(&self.#field_n),}
        }
        "u64" => {
            quote! {.#field_n:sqlx_pg_uint::PgU64::from(&self.#field_n),}
        }
        "u128" => {
            quote! {.#field_n:sqlx_pg_uint::PgU128::from(&self.#field_n),}
        }
        "serde_json::Value" => {
            quote! {.#field_n:serde_json::to_value(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
        }
        "Option<serde_json::Value>" => {
            quote!{.#field_n:if let Some(inp)=&self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},}
        }
        "&serde_json::Value" => {
            quote! {.#field_n:serde_json::to_value(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
        }
        "&Option<serde_json::Value>" => {
            quote!{.#field_n:if let Some(inp)=&self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},}
        }
        _ => {
            if field_type_str.contains("Option") {
                quote!{.#field_n:if let Some(inp)=&self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},}
            } else {
                quote! {.#field_n:serde_json::to_value(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,}
            }
        }
    }
}
* */

fn std_sft_pg(
    field_n: &syn::Ident,
    struct_to_derivation: &mut Vec<proc_macro2::TokenStream>,
    struct_from_derivation: &mut Vec<proc_macro2::TokenStream>,
    field_type_str: &str,
) {
    let field_n_str = field_n.to_string();
    match field_type_str {
        "Option<u8>" => {
            struct_to_derivation
                .push(quote! {#field_n:self.#field_n.map(|x| {sqlx_pg_uint::PgU8::from(x)}),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.map(|x| x.to_uint()),});
        }
        "Option<u16>" => {
            struct_to_derivation
                .push(quote! {#field_n:self.#field_n.map(|x| {sqlx_pg_uint::PgU16::from(x)}),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.map(|x| x.to_uint()),});
        }
        "Option<u32>" => {
            struct_to_derivation
                .push(quote! {#field_n:self.#field_n.map(|x| {sqlx_pg_uint::PgU32::from(x)}),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.map(|x| x.to_uint()),});
        }
        "Option<u64>" => {
            struct_to_derivation
                .push(quote! {#field_n:self.#field_n.map(|x| {sqlx_pg_uint::PgU64::from(x)}),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.map(|x| x.to_uint()),});
        }
        "Option<u128>" => {
            struct_to_derivation
                .push(quote! {#field_n:self.#field_n.map(|x| {sqlx_pg_uint::PgU128::from(x)}),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.map(|x| x.to_uint()),});
        }
        "u8" => {
            struct_to_derivation.push(quote! {#field_n:sqlx_pg_uint::PgU8::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u16" => {
            struct_to_derivation.push(quote! {#field_n:sqlx_pg_uint::PgU16::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u32" => {
            struct_to_derivation.push(quote! {#field_n:sqlx_pg_uint::PgU32::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u64" => {
            struct_to_derivation.push(quote! {#field_n:sqlx_pg_uint::PgU64::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "u128" => {
            struct_to_derivation.push(quote! {#field_n:sqlx_pg_uint::PgU128::from(self.#field_n),});
            struct_from_derivation.push(quote! {#field_n:self.#field_n.to_uint(),});
        }
        "serde_json::Value" => {
            struct_to_derivation.push(quote! {#field_n:serde_json::to_value(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:serde_json::from_value(self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "Option<serde_json::Value>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::from_value(inp).context(format!["failed to deseriazlie field:{}",#field_n_str])?)}else{None},});
        }
        _ => {
            if field_type_str.contains("Option") {
                struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
                struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::from_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            } else {
                struct_to_derivation.push(quote! {#field_n:serde_json::to_value(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
                struct_from_derivation
                    .push(quote! {#field_n:serde_json::from_value(self.#field_n).context(format!["failed to deserialize field:{}", #field_n_str])?,});
            }
        }
    };
}
/*
fn std_sft_sqlite_ref(
    field_n: &syn::Ident,
    struct_to_derivation: &mut Vec<proc_macro2::TokenStream>,
    struct_from_derivation: &mut Vec<proc_macro2::TokenStream>,
    field_type_str: &str,
) {
    let field_n_str = field_n.to_string();
    match field_type_str {
        "Option<u8>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(i8::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(u8::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "Option<u16>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(i16::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(u16::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "Option<u32>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(i32::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(u32::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "Option<u64>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(i64::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(u64::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "u8" => {
            struct_to_derivation.push(quote! {#field_n:i8::try_from(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u8::try_from(&self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "u16" => {
            struct_to_derivation.push(quote! {#field_n:i16::try_from(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u16::try_from(&self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "u32" => {
            struct_to_derivation.push(quote! {#field_n:i32::try_from(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u32::try_from(&self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "u64" => {
            struct_to_derivation.push(quote! {#field_n:i64::try_from(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u64::try_from(&self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "serde_json::Value" => {
            struct_to_derivation.push(quote! {#field_n:serde_json::to_value(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:serde_json::from_value(&self.#field_n).context(format!["failed to eeserialize field:{}",#field_n_str])?,});
        }
        "Option<serde_json::Value>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(serde_json::from_value(inp).context(format!["failed to deserialize field:{}",self.#field_n])?)}else{None},});
        }
        _ => {
            if field_type_str.contains("Option") {
                struct_to_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
                struct_from_derivation.push(quote!{#field_n:if let Some(inp)=&self.#field_n{Some(serde_json::from_value(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
            } else {
                struct_to_derivation.push(quote! {#field_n:serde_json::to_value(&self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
                struct_from_derivation
                    .push(quote! {#field_n:serde_json::from_value(&self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
            }
        }
    };
}
* */
fn std_sft_sqlite(
    field_n: &syn::Ident,
    struct_to_derivation: &mut Vec<proc_macro2::TokenStream>,
    struct_from_derivation: &mut Vec<proc_macro2::TokenStream>,
    field_type_str: &str,
) {
    let field_n_str = field_n.to_string();
    match field_type_str {
        "Option<u8>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(i8::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(u8::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "Option<u16>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(i16::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(u16::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "Option<u32>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(i32::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(u32::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "Option<u64>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(i64::try_from(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(u64::try_from(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
        }
        "Option<Uuid>" => {
            struct_to_derivation
                .push(quote! {#field_n:self.#field_n.map(|x| x.hyphenated().to_string()),});
            struct_from_derivation
                .push(quote! {#field_n:self.#field_n.map(|x| Uuid::parse_str(x.as_str())),});
        }
        "Uuid" => {
            struct_to_derivation.push(quote! {#field_n:self.#field_n.hyphenated().to_string(),});
            struct_from_derivation.push(quote! {#field_n:Uuid::parse_str(&self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "u8" => {
            struct_to_derivation.push(quote! {#field_n:i8::try_from(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u8::try_from(self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "u16" => {
            struct_to_derivation.push(quote! {#field_n:i16::try_from(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u16::try_from(self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "u32" => {
            struct_to_derivation.push(quote! {#field_n:i32::try_from(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u32::try_from(self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "u64" => {
            struct_to_derivation.push(quote! {#field_n:i64::try_from(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:u64::try_from(self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
        }
        "serde_json::Value" => {
            struct_to_derivation.push(quote! {#field_n:serde_json::to_value(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
            struct_from_derivation.push(quote! {#field_n:serde_json::from_value(self.#field_n).context(format!["failed to eeserialize field:{}",#field_n_str])?,});
        }
        "Option<serde_json::Value>" => {
            struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
            struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::from_value(inp).context(format!["failed to deserialize field:{}",self.#field_n])?)}else{None},});
        }
        _ => {
            if field_type_str.contains("Option") {
                struct_to_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::to_value(inp).context(format!["failed to serialize field:{}",#field_n_str])?)}else{None},});
                struct_from_derivation.push(quote!{#field_n:if let Some(inp)=self.#field_n{Some(serde_json::from_value(inp).context(format!["failed to deserialize field:{}",#field_n_str])?)}else{None},});
            } else {
                struct_to_derivation.push(quote! {#field_n:serde_json::to_value(self.#field_n).context(format!["failed to serialize field:{}",#field_n_str])?,});
                struct_from_derivation
                    .push(quote! {#field_n:serde_json::from_value(self.#field_n).context(format!["failed to deserialize field:{}",#field_n_str])?,});
            }
        }
    };
}
/*
fn std_sfd_sf_ref(
    field_names: &Vec<String>,
    transitional_struct_types: &Vec<&'static str>,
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
            struct_to_derivation.push(quote! {#field_n: &self.#field_n,});
            struct_from_derivation.push(quote! {#field_n: &self.#field_n,});
        } else {
            if postgres {
                std_sft_pg_ref(
                    &field_n,
                    &mut struct_to_derivation,
                    &mut struct_from_derivation,
                    &field_type_str,
                );
            } else {
                std_sft_sqlite_ref(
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

* */
fn std_sfd_sf(
    field_names: &Vec<String>,
    transitional_struct_types: &Vec<&'static str>,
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
            struct_to_derivation.push(quote! {#field_n: self.#field_n,});
            struct_from_derivation.push(quote! {#field_n: self.#field_n,});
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
        /*
        pub struct #ref_sql_struct_name{
            #(#ref_struct_fields)*
        }
        * */
        impl #name{
            /*
            pub fn to_sql_ref<'a>(&'a self) -> anyhow::Result<&'a #sql_struct_name>
            {
                Ok(#sql_struct_name{
                    #(#ref_struct_to_derivation)*
                })
            }
            * */
            pub fn to_sql(self) -> anyhow::Result<#sql_struct_name>{
                Ok(#sql_struct_name{
                    #(#struct_to_derivation)*
                })
            }
        }
        impl #sql_struct_name{
            /*
            pub fn from_sql_ref<'a>(&'a self) -> anyhow::Result<&'a #name>{
                Ok(#name{
                    #(#ref_struct_from_derivation)*
                })
            }
            * */
            pub fn from_sql(self) -> anyhow::Result<#name>{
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
            return syn::Error::new_spanned(name, "SQl structs must have a field")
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
        #imps
        #to_query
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
            return syn::Error::new_spanned(name, "SQl structs must have a field")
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
        #imps
        #to_query
    };
    //panic!("{}", generate.to_string());
    generate.into()
}
