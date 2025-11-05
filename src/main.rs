use std::fs;
use std::sync::{Mutex, Arc};
use serde::{Deserialize, Serialize};
use chrono::Utc;
use sha2::{Sha256, Digest};
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use actix_cors::Cors;
use actix_web::middleware::Logger;
use std::env;
use dotenv::dotenv;
use env_logger;


#[derive(Serialize, Deserialize, Debug, Clone)]
struct Transaction {
    sender: String,
    recipient: String,
    amount: f64,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
struct Block {
    timestamp: i64,
    transactions: Vec<Transaction>,
    previous_hash: String,
    nonce: u64,
    hash: String,
}

impl Block {
    fn new_block(transactions: Vec<Transaction>, previous_hash: String) -> Self {
        // TODO: initialize timestamp, nonce, and calculate initial hash
        let timestamp = Utc::now().timestamp();
        let mut block =Block {
            timestamp: Utc::now().timestamp(),
            transactions,
            previous_hash,
            nonce: 0,
            hash: String::new(),
        };
        block.calculate_hash();
        block //returning blck for giving ownership back
    }

    fn calculate_hash(&self) -> String {
        // TODO: implement hashing logic using SHA256
        let mut string_to_hash = Sha256::new();
        string_to_hash.update(format!("{:?}{:?}{:?}{:?}", self.timestamp, self.transactions, self.previous_hash, self.nonce));
        format!("{:x}", string_to_hash.finalize())
    }

    fn mine_block(&mut self, difficulty: usize) {
        // TODO: implement proof-of-work mining
        while &self.hash[0..difficulty] != "0".repeat(difficulty).as_str(){
            self.nonce += 1;
            self.hash = self.calculate_hash()
        }
    }
}

// ----------------------------
// Blockchain Struct
// ----------------------------
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Blockchain {
    blocks: Vec<Block>,
    difficulty: usize,
}

impl Blockchain {
    fn new() -> Self {
        // TODO: create genesis block and return initialized blockchain
        let genesis_block = Block::new_block(vec![], "genesis_block".to_string());
        Blockchain {
            blocks: vec![genesis_block],
            difficulty: 2,
        }
    }

    fn add_block(&mut self, transactions: Vec<Transaction>) {
        // TODO: get previous hash, create new block, mine it, and push to chain
    }

    fn validate(&self) -> bool {
        // TODO: verify hashes and previous links between blocks
        true
    }

    fn save_to_file(&self, filename: &str) -> std::io::Result<()> {
        // TODO: serialize blockchain and write to file
        Ok(())
    }

    fn load_from_file(filename: &str) -> std::io::Result<Self> {
        // TODO: load blockchain from file and deserialize
        Ok(Blockchain::new())
    }
}

// ----------------------------
// Application State
// ----------------------------
struct AppState {
    blockchain: Mutex<Blockchain>,
}

// ----------------------------
// Handlers / Routes
// ----------------------------

/// GET /chain
/// Returns the entire blockchain
async fn get_chain(data: web::Data<Arc<AppState>>) -> impl Responder {
    let blockchain = data.blockchain.lock().unwrap().clone();
    HttpResponse::Ok().json(blockchain)
}

/// POST /add_block
/// Adds a new block with the given transactions
async fn add_block(data: web::Data<Arc<AppState>>, transactions: web::Json<Vec<Transaction>>) -> impl Responder {
    let mut blockchain = data.blockchain.lock().unwrap();
    blockchain.add_block(transactions.into_inner());
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Block added successfully (TODO: implement logic)"
    }))
}

/// GET /validate
/// Checks if the blockchain is valid
async fn validate_chain(data: web::Data<Arc<AppState>>) -> impl Responder {
    let blockchain = data.blockchain.lock().unwrap();
    let valid = blockchain.validate();
    HttpResponse::Ok().json(serde_json::json!({
        "valid": valid
    }))
}

/// GET /latest_block
/// Returns the most recent block
async fn latest_block(data: web::Data<Arc<AppState>>) -> impl Responder {
    let blockchain = data.blockchain.lock().unwrap();
    let latest = blockchain.blocks.last();
    HttpResponse::Ok().json(latest)
}

// ----------------------------
// Main Entry Point
// ----------------------------
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let address = format!("{}:{}", host, port);

    let filename = "blockchain.json";

    // TODO: Try loading from file, else create new blockchain
    let blockchain = Blockchain::new();

    let app_state = Arc::new(AppState {
        blockchain: Mutex::new(blockchain),
    });

    println!("🚀 Starting blockchain server on {}", address);

    HttpServer::new(move || {
        let cors = Cors::permissive();
        
        App::new()
            .wrap(cors)
            .wrap(Logger::default())
            .app_data(web::Data::new(app_state.clone()))
            .route("/chain", web::get().to(get_chain))
            .route("/add_block", web::post().to(add_block))
            .route("/validate", web::get().to(validate_chain))
            .route("/latest_block", web::get().to(latest_block))
    })
    .bind(&address)?
    .run()
    .await
}


