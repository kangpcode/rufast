//! Lightweight in-process job queue (fastqueue) for Rufast.

use tokio::sync::mpsc;

/// A simple bounded async queue.
pub struct Queue<T> {
    tx: mpsc::Sender<T>,
    rx: mpsc::Receiver<T>,
}

impl<T> Queue<T> {
    pub fn new(capacity: usize) -> Self {
        let (tx, rx) = mpsc::channel(capacity);
        Self { tx, rx }
    }

    pub fn sender(&self) -> mpsc::Sender<T> {
        self.tx.clone()
    }

    pub async fn recv(&mut self) -> Option<T> {
        self.rx.recv().await
    }
}
