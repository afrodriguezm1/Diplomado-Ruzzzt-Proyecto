use crate::{DBPool, Result, data::*, db, error::Error::*};
use serde_derive::Deserialize;
use tokio::fs;
use uuid::Uuid;
use warp::{Reply, http::StatusCode, multipart::FormData, multipart::Part, reject, reply::json};

use bytes::BufMut;
use futures::TryStreamExt;

#[derive(Deserialize)]
pub struct SearchQuery {
    search: Option<String>,
}

pub async fn health_handler(db_pool: DBPool) -> Result<impl Reply> {
    let db = db::get_db_con(&db_pool)
        .await
        .map_err(|e| reject::custom(e))?;
    db.execute("SELECT 1", &[])
        .await
        .map_err(|e| reject::custom(DBQueryError(e)))?;
    Ok(StatusCode::OK)
}

pub async fn list_todos_handler(query: SearchQuery, db_pool: DBPool) -> Result<impl Reply> {
    let todos = db::fetch_todos(&db_pool, query.search)
        .await
        .map_err(|e| reject::custom(e))?;
    Ok(json::<Vec<_>>(
        &todos.into_iter().map(|t| TodoResponse::of(t)).collect(),
    ))
}

pub async fn create_todo_handler(body: TodoRequest, db_pool: DBPool) -> Result<impl Reply> {
    Ok(json(&TodoResponse::of(
        db::create_todo(&db_pool, body)
            .await
            .map_err(|e| reject::custom(e))?,
    )))
}

pub async fn update_todo_handler(
    id: i32,
    body: TodoUpdateRequest,
    db_pool: DBPool,
) -> Result<impl Reply> {
    Ok(json(&TodoResponse::of(
        db::update_todo(&db_pool, id, body)
            .await
            .map_err(|e| reject::custom(e))?,
    )))
}

pub async fn delete_todo_handler(id: i32, db_pool: DBPool) -> Result<impl Reply> {
    db::delete_todo(&db_pool, id)
        .await
        .map_err(|e| reject::custom(e))?;
    Ok(StatusCode::OK)
}

// Files =====================================

pub async fn list_files_handler(query: SearchQuery, db_pool: DBPool) -> Result<impl Reply> {
    let files = db::fetch_files(&db_pool, query.search)
        .await
        .map_err(|e| reject::custom(e))?;
    Ok(json(
        &files
            .into_iter()
            .map(|f| FileResponse::of(f))
            .collect::<Vec<_>>(),
    ))
}

pub async fn create_file_handler(body: FileRequest, db_pool: DBPool) -> Result<impl Reply> {
    Ok(json(&FileResponse::of(
        db::create_file(&db_pool, body)
            .await
            .map_err(|e| reject::custom(e))?,
    )))
}

// pub async fn handle_upload(form: FormData) -> Result<impl Reply> {
//     print!("{:?}", form);
//     let parts: Vec<Part> = form.try_collect().await.map_err(|e| {
//         reject::custom(ReadFileError(std::io::Error::new(
//             std::io::ErrorKind::Other,
//             e,
//         )))
//     })?;

//     for mut part in parts {
//         if part.name() == "file" {
//             let file_name = part.filename().unwrap_or("uploaded_file").to_string();

//             let uuid = Uuid::new_v4();
//             let new_file_name = format!("{}_{}", uuid, file_name);

//             let data = part
//                 .stream()
//                 .try_fold(Vec::new(), |mut acc, bytes| async move {
//                     acc.put(bytes);
//                     Ok(acc)
//                 })
//                 .await
//                 .map_err(|e| {
//                     reject::custom(ReadFileError(std::io::Error::new(
//                         std::io::ErrorKind::Other,
//                         e,
//                     )))
//                 })?;

//             // Guardar archivo
//             fs::write(format!("./uploads/{}", new_file_name), data)
//                 .await
//                 .map_err(|e| {
//                     reject::custom(ReadFileError(std::io::Error::new(
//                         std::io::ErrorKind::Other,
//                         e,
//                     )))
//                 })?;

//             return Ok(format!("File '{}' uploaded successfully!", new_file_name));
//         }
//     }

//     Ok("No file found in the upload".to_string())
// }
