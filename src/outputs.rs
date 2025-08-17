use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Debug)]
pub struct CreateOrderResponse {
    pub order_id: u32
}


#[derive(Serialize, Deserialize)]
pub struct DeleteOrderResponse {
    pub filled_qty: u32,
    pub average_price: u32
}

#[derive(Serialize, Deserialize)]
pub struct Depth {
    pub bids: Vec<[u32; 2]>,    // [price, quantity] format like Binance
    pub asks: Vec<[u32; 2]>,    // [price, quantity] format like Binance
    pub lastUpdateId: String
}