// This is our last exercise. Let's go down a more unstructured path!
// Try writing an **asynchronous REST API** to expose the functionality
// of the ticket management system we built throughout the course.
// It should expose endpoints to:
//  - Create a ticket
//  - Retrieve ticket details
//  - Patch a ticket
//
// Use Rust's package registry, crates.io, to find the dependencies you need
// (if any) to build this system.


use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};

use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
};

// -------------------------
// MODELO DE DATOS
// -------------------------

#[derive(Debug, Clone, Serialize)]
struct Ticket {
    id: u64,
    title: String,
    description: String,
}

// Datos necesarios para crear un ticket.
#[derive(Deserialize)]
struct CreateTicket {
    title: String,
    description: String,
}

// Datos opcionales para modificar un ticket.
#[derive(Deserialize)]
struct PatchTicket {
    title: Option<String>,
    description: Option<String>,
}

// -------------------------
// ESTADO COMPARTIDO
// -------------------------

#[derive(Clone)]
struct AppState {
    tickets: Arc<Mutex<HashMap<u64, Ticket>>>,
    next_id: Arc<AtomicU64>,
}

// -------------------------
// POST: CREAR TICKET
// -------------------------

async fn create_ticket(
    State(state): State<AppState>,
    Json(payload): Json<CreateTicket>,
) -> (StatusCode, Json<Ticket>) {
    let id = state.next_id.fetch_add(1, Ordering::Relaxed);

    let ticket = Ticket {
        id,
        title: payload.title,
        description: payload.description,
    };

    state.tickets.lock().unwrap().insert(id, ticket.clone());

    (StatusCode::CREATED, Json(ticket))
}

// -------------------------
// GET: CONSULTAR TICKET
// -------------------------

async fn get_ticket(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Ticket>, StatusCode> {
    let tickets = state.tickets.lock().unwrap();

    match tickets.get(&id) {
        Some(ticket) => Ok(Json(ticket.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

// -------------------------
// PATCH: MODIFICAR TICKET
// -------------------------

async fn patch_ticket(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<PatchTicket>,
) -> Result<Json<Ticket>, StatusCode> {
    let mut tickets = state.tickets.lock().unwrap();

    let ticket = tickets
        .get_mut(&id)
        .ok_or(StatusCode::NOT_FOUND)?;

    if let Some(title) = payload.title {
        ticket.title = title;
    }

    if let Some(description) = payload.description {
        ticket.description = description;
    }

    Ok(Json(ticket.clone()))
}

// -------------------------
// MAIN: ARRANCAR SERVIDOR
// -------------------------

#[tokio::main]
async fn main() {
    let state = AppState {
        tickets: Arc::new(Mutex::new(HashMap::new())),
        next_id: Arc::new(AtomicU64::new(1)),
    };

    let app = Router::new()
        .route("/tickets", post(create_ticket))
        .route("/tickets/{id}", get(get_ticket).patch(patch_ticket))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Servidor escuchando en http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}

