use actix::prelude::*;
use actix_web::{web, Error, HttpRequest, HttpResponse};
use actix_web_actors::ws;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use uuid::Uuid;

/// Durée du heartbeat WebSocket
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
/// Timeout du client si aucun heartbeat reçu
const CLIENT_TIMEOUT: Duration = Duration::from_secs(10);

/// Messages WebSocket supportés
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    /// Ping pour maintenir la connexion
    Ping { timestamp: i64 },
    /// Pong en réponse au ping
    Pong { timestamp: i64 },
    /// Données de synchronisation
    Sync { 
        table: String, 
        action: String, 
        data: serde_json::Value 
    },
    /// Notification générale
    Notification { 
        message: String, 
        level: String 
    },
    /// Erreur
    Error { 
        message: String, 
        code: Option<i32> 
    },
}

/// Session WebSocket pour un client
pub struct WsSession {
    /// ID unique de la session
    pub id: Uuid,
    /// Timestamp du dernier heartbeat
    pub hb: Instant,
    /// Nom du client (optionnel)
    pub name: Option<String>,
}

impl WsSession {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            hb: Instant::now(),
            name: None,
        }
    }

    /// Démarre le heartbeat pour maintenir la connexion
    fn hb(&self, ctx: &mut <Self as Actor>::Context) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            // Vérifier si le client répond
            if Instant::now().duration_since(act.hb) > CLIENT_TIMEOUT {
                log::warn!("Client WebSocket timeout, déconnexion");
                ctx.stop();
                return;
            }

            // Envoyer un ping
            let ping_msg = WsMessage::Ping {
                timestamp: chrono::Utc::now().timestamp(),
            };
            
            if let Ok(msg) = serde_json::to_string(&ping_msg) {
                ctx.ping(msg.as_bytes());
            }
        });
    }

    /// Traite les messages WebSocket reçus
    fn handle_message(&mut self, msg: &str, ctx: &mut ws::WebsocketContext<Self>) {
        match serde_json::from_str::<WsMessage>(msg) {
            Ok(ws_msg) => {
                match ws_msg {
                    WsMessage::Ping { timestamp } => {
                        // Répondre avec un pong
                        let pong = WsMessage::Pong { timestamp };
                        if let Ok(response) = serde_json::to_string(&pong) {
                            ctx.text(response);
                        }
                    }
                    WsMessage::Pong { .. } => {
                        // Mettre à jour le heartbeat
                        self.hb = Instant::now();
                    }
                    WsMessage::Sync { table, action, data } => {
                        log::info!("Synchronisation reçue: {} {} sur {}", action, table, data);
                        // Ici, vous pouvez traiter la synchronisation des données
                        // Par exemple, sauvegarder en base de données
                        
                        // Confirmer la réception
                        let notification = WsMessage::Notification {
                            message: format!("Synchronisation {} {} effectuée", action, table),
                            level: "info".to_string(),
                        };
                        if let Ok(response) = serde_json::to_string(&notification) {
                            ctx.text(response);
                        }
                    }
                    WsMessage::Notification { message, level } => {
                        log::info!("Notification reçue [{}]: {}", level, message);
                    }
                    WsMessage::Error { message, code } => {
                        log::error!("Erreur WebSocket [{}]: {}", code.unwrap_or(0), message);
                    }
                }
            }
            Err(e) => {
                log::error!("Erreur de parsing du message WebSocket: {}", e);
                let error_msg = WsMessage::Error {
                    message: "Format de message invalide".to_string(),
                    code: Some(400),
                };
                if let Ok(response) = serde_json::to_string(&error_msg) {
                    ctx.text(response);
                }
            }
        }
    }
}

impl Actor for WsSession {
    type Context = ws::WebsocketContext<Self>;

    /// Appelé quand l'acteur démarre
    fn started(&mut self, ctx: &mut Self::Context) {
        log::info!("Nouvelle session WebSocket démarrée: {}", self.id);
        self.hb(ctx);
    }

    /// Appelé quand l'acteur s'arrête
    fn stopped(&mut self, _ctx: &mut Self::Context) {
        log::info!("Session WebSocket fermée: {}", self.id);
    }
}

/// Handler pour les messages WebSocket
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.hb = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.hb = Instant::now();
            }
            Ok(ws::Message::Text(text)) => {
                let text = text.trim();
                self.handle_message(text, ctx);
            }
            Ok(ws::Message::Binary(bin)) => {
                // Convertir les données binaires en texte si possible
                if let Ok(text) = String::from_utf8(bin.to_vec()) {
                    self.handle_message(&text, ctx);
                } else {
                    log::warn!("Données binaires non supportées");
                }
            }
            Ok(ws::Message::Close(reason)) => {
                log::info!("Connexion WebSocket fermée: {:?}", reason);
                ctx.stop();
            }
            _ => ctx.stop(),
        }
    }
}

/// Point d'entrée pour les connexions WebSocket
pub async fn websocket_handler(
    req: HttpRequest,
    stream: web::Payload,
) -> Result<HttpResponse, Error> {
    log::info!("Nouvelle connexion WebSocket depuis: {:?}", req.peer_addr());
    
    let session = WsSession::new();
    let resp = ws::start(session, &req, stream)?;
    
    Ok(resp)
}

/// Handler pour obtenir les informations de connexion WebSocket
pub async fn websocket_info() -> Result<HttpResponse, Error> {
    let info = serde_json::json!({
        "websocket_endpoint": "/ws",
        "supported_messages": [
            "ping", "pong", "sync", "notification", "error"
        ],
        "heartbeat_interval_seconds": HEARTBEAT_INTERVAL.as_secs(),
        "client_timeout_seconds": CLIENT_TIMEOUT.as_secs(),
        "status": "active"
    });
    
    Ok(HttpResponse::Ok().json(info))
}