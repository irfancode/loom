use crate::storage::DatabaseProperty;
use crate::web::state::{AppState, WsEvent};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{delete, get, post, put};
use axum::Router;
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_http::cors::CorsLayer;

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // Pages
        .route("/api/pages", get(list_pages).post(create_page))
        .route("/api/pages/{id}", get(get_page).put(update_page).delete(delete_page))
        .route("/api/pages/{id}/markdown", get(export_md))
        .route("/api/search", get(search_pages))
        // Favorites
        .route("/api/favorites", get(list_favorites))
        .route("/api/pages/{id}/favorite", post(toggle_favorite))
        // Tags
        .route("/api/tags", get(list_all_tags))
        .route("/api/pages/{id}/tags", get(get_page_tags).post(add_tag))
        .route("/api/pages/{id}/tags/{tag}", delete(remove_tag))
        // Blocks
        .route("/api/pages/{page_id}/blocks", get(get_blocks).post(create_block))
        .route("/api/pages/{page_id}/blocks/reorder", post(reorder_blocks))
        .route("/api/pages/{page_id}/blocks/{block_id}", get(get_block).put(update_block).delete(delete_block))
        // Database Rows
        .route("/api/pages/{db_id}/rows", get(get_rows).post(create_row))
        .route("/api/pages/{db_id}/rows/{row_id}", get(get_row).put(update_row).delete(delete_row))
        // Database Schema
        .route("/api/pages/{db_id}/schema", get(get_schema).put(set_schema))
        // Templates
        .route("/api/templates", get(list_templates_handler))
        .route("/api/pages/from-template/{template_name}", post(create_from_template))
        // Backlinks
        .route("/api/pages/{id}/backlinks", get(get_backlinks))
        // Books
        .route("/api/books", get(list_books).post(create_book))
        .route("/api/books/{id}", get(get_book))
        .route("/api/books/{id}/chapters", get(get_chapters).post(create_chapter))
        .route("/api/books/{id}/chapters/reorder", post(reorder_chapters))
        .route("/api/books/{id}/publish", post(toggle_publish))
        .route("/api/books/{id}/cover", put(set_cover))
        .route("/api/books/{id}/invites", get(list_invites).post(create_invite))
        .route("/api/invites/{id}", delete(revoke_invite))
        // Public reader
        .route("/book/{id}", get(public_book_reader))
        // WebSocket
        .route("/api/ws", get(ws_handler))
        // Frontend
        .route("/", get(index_html))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

// ── Static frontend ──

async fn index_html() -> axum::response::Html<&'static str> {
    axum::response::Html(include_str!("../../webui/index.html"))
}

// ── Response types ──

#[derive(Serialize)]
struct PageResponse {
    id: String,
    title: String,
    content: String,
    created_at: String,
    updated_at: String,
    parent_id: Option<String>,
    icon: Option<String>,
    page_type: String,
    favorited: bool,
    tags: Vec<String>,
    cover_image: Option<String>,
    published: bool,
    position: i32,
}

impl From<crate::storage::Page> for PageResponse {
    fn from(p: crate::storage::Page) -> Self {
        Self {
            id: p.id,
            title: p.title,
            content: p.content,
            created_at: p.created_at,
            updated_at: p.updated_at,
            parent_id: p.parent_id,
            icon: p.icon,
            page_type: p.page_type.as_str().to_string(),
            favorited: p.favorited,
            tags: p.tags,
            cover_image: p.cover_image,
            published: p.published,
            position: p.position,
        }
    }
}

#[derive(Serialize)]
struct BlockResponse {
    id: String,
    page_id: String,
    block_type: String,
    content: String,
    properties: String,
    position: i32,
    parent_block_id: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<crate::storage::Block> for BlockResponse {
    fn from(b: crate::storage::Block) -> Self {
        Self {
            id: b.id,
            page_id: b.page_id,
            block_type: b.block_type,
            content: b.content,
            properties: b.properties,
            position: b.position,
            parent_block_id: b.parent_block_id,
            created_at: b.created_at,
            updated_at: b.updated_at,
        }
    }
}

#[derive(Serialize)]
struct RowResponse {
    id: String,
    database_id: String,
    properties: serde_json::Value,
    created_at: String,
    updated_at: String,
}

impl From<crate::storage::DatabaseRow> for RowResponse {
    fn from(r: crate::storage::DatabaseRow) -> Self {
        let props: serde_json::Value =
            serde_json::from_str(&r.properties).unwrap_or(serde_json::Value::Object(Default::default()));
        Self {
            id: r.id,
            database_id: r.database_id,
            properties: props,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Serialize)]
struct BacklinkResponse {
    source_page_id: String,
    source_page_title: String,
    context: String,
}

#[derive(Serialize)]
struct TagCount {
    tag: String,
    count: usize,
}

// ── Pages ──

async fn list_pages(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ListPagesParams>,
) -> Result<Json<Vec<PageResponse>>, AppError> {
    let pages = state.list_pages(params.parent_id.as_deref())?;
    Ok(Json(pages.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct ListPagesParams {
    parent_id: Option<String>,
}

async fn get_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<PageResponse>, AppError> {
    let page = state.get_page(&id)?.ok_or(AppError::NotFound)?;
    Ok(Json(page.into()))
}

#[derive(Deserialize)]
struct CreatePageBody {
    title: Option<String>,
    #[serde(rename = "type")]
    page_type: Option<String>,
    parent_id: Option<String>,
}

async fn create_page(
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreatePageBody>,
) -> Result<(StatusCode, Json<PageResponse>), AppError> {
    let page = state.create_page(
        body.title.as_deref().unwrap_or("Untitled"),
        body.page_type.as_deref().unwrap_or("document"),
        body.parent_id.as_deref(),
    )?;
    let _ = state.ws_tx.send(WsEvent::PageCreated { page: page.clone() });
    Ok((StatusCode::CREATED, Json(page.into())))
}

#[derive(Deserialize)]
struct UpdatePageBody {
    title: Option<String>,
    content: Option<String>,
    icon: Option<String>,
}

async fn update_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<UpdatePageBody>,
) -> Result<Json<PageResponse>, AppError> {
    if let Some(title) = &body.title {
        state.update_title(&id, title)?;
    }
    if let Some(content) = &body.content {
        state.update_content(&id, content)?;
    }
    if body.icon.is_some() {
        state.update_icon(&id, body.icon.as_deref())?;
    }
    let page = state.get_page(&id)?.ok_or(AppError::NotFound)?;
    let _ = state.ws_tx.send(WsEvent::PageUpdated { page: page.clone() });
    Ok(Json(page.into()))
}

async fn delete_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    state.delete_page(&id)?;
    let _ = state.ws_tx.send(WsEvent::PageDeleted { page_id: id });
    Ok(StatusCode::NO_CONTENT)
}

async fn export_md(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<String, AppError> {
    let md = state.export_markdown(&id)?;
    Ok(md)
}

#[derive(Serialize)]
struct SearchResultItem {
    #[serde(rename = "type")]
    result_type: String,
    id: String,
    page_id: Option<String>,
    title: Option<String>,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    block_type: Option<String>,
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    #[serde(rename = "type")]
    search_type: Option<String>,
    page_id: Option<String>,
    limit: Option<usize>,
}

async fn search_pages(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchParams>,
) -> Result<Json<Vec<SearchResultItem>>, AppError> {
    let q = &params.q;
    if q.is_empty() {
        return Ok(Json(Vec::new()));
    }

    let mut results = Vec::new();

    match params.search_type.as_deref() {
        Some("blocks") => {
            let blocks = state.search_blocks(q, params.page_id.as_deref())?;
            for b in blocks {
                results.push(SearchResultItem {
                    result_type: "block".to_string(),
                    id: b.id,
                    page_id: Some(b.page_id),
                    title: None,
                    content: b.content,
                    block_type: Some(b.block_type),
                });
            }
        }
        Some("pages") | None => {
            let pages = state.search_pages(q)?;
            for p in &pages {
                results.push(SearchResultItem {
                    result_type: "page".to_string(),
                    id: p.id.clone(),
                    page_id: None,
                    title: Some(p.title.clone()),
                    content: p.content.clone(),
                    block_type: None,
                });
            }
            // Also search blocks if not restricted to pages only
            if params.search_type.is_none() {
                let blocks = state.search_blocks(q, params.page_id.as_deref())?;
                for b in blocks {
                    // Get page title for context
                    let page_title = state.get_page(&b.page_id).ok().flatten().map(|p| p.title);
                    results.push(SearchResultItem {
                        result_type: "block".to_string(),
                        id: b.id,
                        page_id: Some(b.page_id),
                        title: page_title,
                        content: b.content,
                        block_type: Some(b.block_type),
                    });
                }
            }
        }
        _ => {}
    }

    if let Some(limit) = params.limit {
        results.truncate(limit);
    }

    Ok(Json(results))
}

// ── Favorites ──

async fn list_favorites(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PageResponse>>, AppError> {
    let pages = state.list_favorites()?;
    Ok(Json(pages.into_iter().map(Into::into).collect()))
}

async fn toggle_favorite(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let favorited = state.toggle_favorite(&id)?;
    let _ = state.ws_tx.send(WsEvent::FavoriteToggled { page_id: id, favorited });
    Ok(Json(serde_json::json!({"favorited": favorited})))
}

// ── Tags ──

async fn list_all_tags(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<TagCount>>, AppError> {
    let tags = state.list_all_tags()?;
    Ok(Json(
        tags.into_iter()
            .map(|(tag, count)| TagCount { tag, count })
            .collect(),
    ))
}

async fn get_page_tags(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<Vec<String>>, AppError> {
    let tags = state.get_page_tags(&id)?;
    Ok(Json(tags))
}

#[derive(Deserialize)]
struct AddTagBody {
    tag: String,
}

async fn add_tag(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<AddTagBody>,
) -> Result<StatusCode, AppError> {
    state.add_tag(&id, &body.tag)?;
    let _ = state.ws_tx.send(WsEvent::TagAdded { page_id: id, tag: body.tag });
    Ok(StatusCode::OK)
}

async fn remove_tag(
    State(state): State<Arc<AppState>>,
    Path((id, tag)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    state.remove_tag(&id, &tag)?;
    let _ = state.ws_tx.send(WsEvent::TagRemoved { page_id: id, tag });
    Ok(StatusCode::NO_CONTENT)
}

// ── Blocks ──

async fn get_blocks(
    State(state): State<Arc<AppState>>,
    Path(page_id): Path<String>,
) -> Result<Json<Vec<BlockResponse>>, AppError> {
    let blocks = state.get_blocks(&page_id)?;
    Ok(Json(blocks.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct CreateBlockBody {
    block_type: String,
    content: String,
    position: i32,
}

async fn get_block(
    State(state): State<Arc<AppState>>,
    Path((_page_id, block_id)): Path<(String, String)>,
) -> Result<Json<BlockResponse>, AppError> {
    let block = state.store.lock().unwrap().get_block(&block_id)
        .map_err(|_| AppError::NotFound)?;
    Ok(Json(block.into()))
}

async fn create_block(
    State(state): State<Arc<AppState>>,
    Path(page_id): Path<String>,
    Json(body): Json<CreateBlockBody>,
) -> Result<(StatusCode, Json<BlockResponse>), AppError> {
    let block = state.create_block(&page_id, &body.block_type, &body.content, body.position)?;
    let _ = state.ws_tx.send(WsEvent::BlockCreated { block: block.clone(), page_id: page_id.clone() });
    Ok((StatusCode::CREATED, Json(block.into())))
}

#[derive(Deserialize)]
struct UpdateBlockBody {
    content: Option<String>,
    block_type: Option<String>,
}

async fn update_block(
    State(state): State<Arc<AppState>>,
    Path((_page_id, block_id)): Path<(String, String)>,
    Json(body): Json<UpdateBlockBody>,
) -> Result<Json<BlockResponse>, AppError> {
    state.update_block(
        &block_id,
        body.content.as_deref().unwrap_or(""),
        body.block_type.as_deref().unwrap_or("text"),
    )?;
    let block = state.store.lock().unwrap().get_block(&block_id)
        .map_err(|_| AppError::NotFound)?;
    let _ = state.ws_tx.send(WsEvent::BlockUpdated { block: block.clone(), page_id: _page_id });
    Ok(Json(block.into()))
}

async fn delete_block(
    State(state): State<Arc<AppState>>,
    Path((page_id, block_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    state.delete_block(&block_id)?;
    let _ = state.ws_tx.send(WsEvent::BlockDeleted { block_id, page_id });
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ReorderBody {
    block_ids: Vec<String>,
}

async fn reorder_blocks(
    State(state): State<Arc<AppState>>,
    Path(page_id): Path<String>,
    Json(body): Json<ReorderBody>,
) -> Result<StatusCode, AppError> {
    state.reorder_blocks(&page_id, &body.block_ids)?;
    let _ = state.ws_tx.send(WsEvent::BlocksReordered { page_id, block_ids: body.block_ids });
    Ok(StatusCode::OK)
}

// ── Database Rows ──

async fn get_rows(
    State(state): State<Arc<AppState>>,
    Path(db_id): Path<String>,
) -> Result<Json<Vec<RowResponse>>, AppError> {
    let rows = state.get_rows(&db_id)?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct CreateRowBody {
    properties: Option<serde_json::Value>,
}

async fn get_row(
    State(state): State<Arc<AppState>>,
    Path((_db_id, row_id)): Path<(String, String)>,
) -> Result<Json<RowResponse>, AppError> {
    let row = state.store.lock().unwrap().get_row(&row_id)
        .map_err(|_| AppError::NotFound)?;
    Ok(Json(row.into()))
}

async fn create_row(
    State(state): State<Arc<AppState>>,
    Path(db_id): Path<String>,
    Json(body): Json<CreateRowBody>,
) -> Result<(StatusCode, Json<RowResponse>), AppError> {
    let props = body
        .properties
        .map(|v| v.to_string())
        .unwrap_or_else(|| "{}".to_string());
    let row = state.create_row(&db_id, &props)?;
    let _ = state.ws_tx.send(WsEvent::RowCreated { row: row.clone(), db_id: db_id.clone() });
    Ok((StatusCode::CREATED, Json(row.into())))
}

#[derive(Deserialize)]
struct UpdateRowBody {
    properties: serde_json::Value,
}

async fn update_row(
    State(state): State<Arc<AppState>>,
    Path((_db_id, row_id)): Path<(String, String)>,
    Json(body): Json<UpdateRowBody>,
) -> Result<Json<RowResponse>, AppError> {
    state.update_row(&row_id, &body.properties.to_string())?;
    let row = state.store.lock().unwrap().get_row(&row_id)
        .map_err(|_| AppError::NotFound)?;
    let _ = state.ws_tx.send(WsEvent::RowUpdated { row: row.clone(), db_id: _db_id });
    Ok(Json(row.into()))
}

async fn delete_row(
    State(state): State<Arc<AppState>>,
    Path((db_id, row_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    state.delete_row(&row_id)?;
    let _ = state.ws_tx.send(WsEvent::RowDeleted { row_id, db_id });
    Ok(StatusCode::NO_CONTENT)
}

// ── Database Schema ──

async fn get_schema(
    State(state): State<Arc<AppState>>,
    Path(db_id): Path<String>,
) -> Result<Json<Vec<DatabaseProperty>>, AppError> {
    let schema = state.get_database_schema(&db_id)?;
    Ok(Json(schema))
}

async fn set_schema(
    State(state): State<Arc<AppState>>,
    Path(db_id): Path<String>,
    Json(schema): Json<Vec<DatabaseProperty>>,
) -> Result<StatusCode, AppError> {
    state.set_database_schema(&db_id, &schema)?;
    let _ = state.ws_tx.send(WsEvent::SchemaUpdated { db_id, schema });
    Ok(StatusCode::OK)
}

// ── Templates ──

async fn list_templates_handler() -> Json<Vec<crate::storage::Template>> {
    Json(crate::storage::list_templates())
}

#[derive(Deserialize)]
struct CreateFromTemplateBody {
    title: Option<String>,
}

async fn create_from_template(
    State(state): State<Arc<AppState>>,
    Path(template_name): Path<String>,
    Json(body): Json<CreateFromTemplateBody>,
) -> Result<(StatusCode, Json<PageResponse>), AppError> {
    let title = body.title.as_deref().unwrap_or(&template_name);
    let page = state.store.lock().unwrap().create_page_from_template(&template_name, title)?;
    Ok((StatusCode::CREATED, Json(page.into())))
}

// ── Books ──

async fn list_books(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PageResponse>>, AppError> {
    let books = state.list_books()?;
    Ok(Json(books.into_iter().map(Into::into).collect()))
}

async fn create_book(
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreatePageBody>,
) -> Result<(StatusCode, Json<PageResponse>), AppError> {
    let page = state.create_page(
        body.title.as_deref().unwrap_or("Untitled Book"),
        "book",
        None,
    )?;
    Ok((StatusCode::CREATED, Json(page.into())))
}

async fn get_book(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let page = state.get_page(&id)?.ok_or(AppError::NotFound)?;
    let chapters = state.get_children(&id)?;
    let invites = state.list_invites(&id)?;
    Ok(Json(serde_json::json!({
        "page": page,
        "chapters": chapters,
        "invites": invites,
    })))
}

async fn get_chapters(
    State(state): State<Arc<AppState>>,
    Path(book_id): Path<String>,
) -> Result<Json<Vec<PageResponse>>, AppError> {
    let chapters = state.get_children(&book_id)?;
    Ok(Json(chapters.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct CreateChapterBody {
    title: String,
}

async fn create_chapter(
    State(state): State<Arc<AppState>>,
    Path(book_id): Path<String>,
    Json(body): Json<CreateChapterBody>,
) -> Result<(StatusCode, Json<PageResponse>), AppError> {
    let chapter = state.create_page(&body.title, "document", Some(&book_id))?;
    Ok((StatusCode::CREATED, Json(chapter.into())))
}

#[derive(Deserialize)]
struct ReorderChaptersBody {
    chapter_ids: Vec<String>,
}

async fn reorder_chapters(
    State(state): State<Arc<AppState>>,
    Path(book_id): Path<String>,
    Json(body): Json<ReorderChaptersBody>,
) -> Result<StatusCode, AppError> {
    state.reorder_children(&book_id, &body.chapter_ids)?;
    Ok(StatusCode::OK)
}

#[derive(Deserialize)]
struct PublishBody {
    published: bool,
}

async fn toggle_publish(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<PublishBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let published = state.set_published(&id, body.published)?;
    Ok(Json(serde_json::json!({"published": published})))
}

#[derive(Deserialize)]
struct CoverBody {
    cover_image: Option<String>,
}

async fn set_cover(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<CoverBody>,
) -> Result<StatusCode, AppError> {
    state.set_cover_image(&id, body.cover_image.as_deref())?;
    Ok(StatusCode::OK)
}

#[derive(Deserialize)]
struct InviteBody {
    email: String,
    role: Option<String>,
}

async fn create_invite(
    State(state): State<Arc<AppState>>,
    Path(book_id): Path<String>,
    Json(body): Json<InviteBody>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let role = body.role.as_deref().unwrap_or("editor");
    let invite = state.create_invite(&book_id, &body.email, role)?;
    Ok((StatusCode::CREATED, Json(serde_json::json!(invite))))
}

async fn list_invites(
    State(state): State<Arc<AppState>>,
    Path(book_id): Path<String>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let invites = state.list_invites(&book_id)?;
    Ok(Json(invites.into_iter().map(|i| serde_json::json!(i)).collect()))
}

async fn revoke_invite(
    State(state): State<Arc<AppState>>,
    Path(invite_id): Path<String>,
) -> Result<StatusCode, AppError> {
    state.revoke_invite(&invite_id)?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Public Book Reader ──

async fn public_book_reader(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<axum::response::Html<String>, AppError> {
    let page = state.get_page(&id)?.ok_or(AppError::NotFound)?;
    if !page.published {
        return Err(AppError::NotFound);
    }
    let chapters = state.get_children(&id)?;

    let mut toc = String::new();
    for (i, ch) in chapters.iter().enumerate() {
        let num = i + 1;
        toc.push_str(&format!(
            r##"<li><a href="#ch-{}">{}. {}</a></li>"##,
            ch.id, num, ch.title
        ));
    }

    let mut body_html = String::new();
    for ch in &chapters {
        body_html.push_str(&format!(
            r##"<section id="ch-{}"><h2>{}</h2><div class="chapter-content">{}</div></section>"##,
            ch.id, ch.title, ch.content
        ));
    }

    let cover = page.cover_image.as_deref().unwrap_or("");
    let cover_html = if !cover.is_empty() {
        format!(r##"<div class="cover"><img src="{}" alt="{}"></div>"##, cover, page.title)
    } else {
        String::new()
    };

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{} – Loom</title>
<style>
  *{{margin:0;padding:0;box-sizing:border-box}}
  body{{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;background:#fafafa;color:#1a1a1a;line-height:1.7;max-width:720px;margin:0 auto;padding:2rem 1rem}}
  .cover{{text-align:center;margin:2rem 0}}
  .cover img{{max-width:100%;max-height:400px;border-radius:8px;box-shadow:0 4px 20px rgba(0,0,0,.1)}}
  h1{{font-size:2rem;margin:1.5rem 0 .5rem;text-align:center}}
  .toc{{background:#fff;border:1px solid #e0e0e0;border-radius:8px;padding:1.5rem;margin:2rem 0}}
  .toc h2{{font-size:1.1rem;margin-bottom:.75rem;color:#666}}
  .toc ol{{padding-left:1.5rem}}
  .toc li{{margin:.4rem 0}}
  .toc a{{color:#2563eb;text-decoration:none}}
  .toc a:hover{{text-decoration:underline}}
  section{{margin:3rem 0}}
  section h2{{font-size:1.5rem;margin-bottom:1rem;padding-bottom:.5rem;border-bottom:1px solid #e0e0e0}}
  .chapter-content{{font-size:1rem}}
  .chapter-content p{{margin:1rem 0}}
  footer{{text-align:center;color:#999;font-size:.85rem;margin:3rem 0;border-top:1px solid #e0e0e0;padding-top:1.5rem}}
</style>
</head>
<body>
  {cover_html}
  <h1>{}</h1>
  <div class="toc"><h2>Table of Contents</h2><ol>{}</ol></div>
  {}
  <footer>Published with Loom</footer>
</body>
</html>"#,
        page.title, page.title, toc, body_html
    );

    Ok(axum::response::Html(html))
}

// ── Backlinks ──

async fn get_backlinks(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<Vec<BacklinkResponse>>, AppError> {
    let backlinks = state.get_backlinks(&id)?;
    Ok(Json(
        backlinks
            .into_iter()
            .map(|b| BacklinkResponse {
                source_page_id: b.source_page_id,
                source_page_title: b.source_page_title,
                context: b.context,
            })
            .collect(),
    ))
}

// ── WebSocket ──

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.ws_tx.subscribe();

    // Forward broadcast events to the client
    let send_task = tokio::spawn(async move {
        while let Ok(event) = rx.recv().await {
            if let Ok(json) = serde_json::to_string(&event) {
                if sender.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    // Read from client (keep alive / pong)
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Ping(data) => {
                    // axum handles pong automatically
                    let _ = data;
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
}

// ── Error handling ──

enum AppError {
    NotFound,
    Internal(anyhow::Error),
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, msg) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not found".to_string()),
            AppError::Internal(e) => {
                (StatusCode::INTERNAL_SERVER_ERROR, format!("Internal: {e}"))
            }
        };
        (status, Json(serde_json::json!({"error": msg}))).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e)
    }
}
