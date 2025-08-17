use std::sync::{Arc, Mutex};

use actix_web::{delete, get, post, web::{Data, Json}, HttpResponse,Responder};

use crate::{inputs::{CreateOrderInput, DeleteOrder}, orderbook::Orderbook, outputs::{CreateOrderResponse, DeleteOrderResponse}};

#[post("/order")]
pub async fn create_order(Json(body): Json<CreateOrderInput>, orderbook: Data<Arc<Mutex<Orderbook>>>) -> impl Responder {
    let price = body.price;
    let quantity = body.quantity;
    let user_id = body.user_id;
    let side = body.side;

    // maintain orderbook logic
    let mut orderbook = orderbook.lock().unwrap();
    let created_order_id = orderbook.create_order(price, quantity, user_id, side);
    
    return HttpResponse::Ok().json(CreateOrderResponse {
        order_id: created_order_id,
    });
}

#[delete("/order")]
pub async fn delete_order(Json(body): Json<DeleteOrder>, orderbook: Data<Arc<Mutex<Orderbook>>>) -> impl Responder {
    let order_id = body.order_id;
    HttpResponse::Ok().json(DeleteOrderResponse {
        filled_qty: 0,
        average_price: 100
    })
}

#[get("/depth")]
pub async fn get_depth(orderbook: Data<Arc<Mutex<Orderbook>>>) -> impl Responder {
    let depth = orderbook.lock().unwrap().get_depth();
    HttpResponse::Ok().json(depth)
}