use std::pin::Pin;

use futures::{Stream, StreamExt};
use tokio::sync::mpsc;
use tonic::{Request, Response, Status};

use crate::pb::greeter_server::Greeter;
use crate::pb::{HelloRequest, HelloResponse};

#[derive(Debug, Default)]
pub struct MyGreeter;

#[tonic::async_trait]
impl Greeter for MyGreeter {
    async fn say_hello(
        &self,
        request: Request<HelloRequest>,
    ) -> Result<Response<HelloResponse>, Status> {
        let resp = HelloResponse {
            msg: format!("Hello {}!", request.into_inner().name),
        };
        Ok(Response::new(resp))
    }

    type SayHelloNTimesStream =
        Pin<Box<dyn Stream<Item = Result<HelloResponse, Status>> + Send + Sync + 'static>>;

    async fn say_hello_n_times(
        &self,
        request: Request<HelloRequest>,
    ) -> Result<Response<Self::SayHelloNTimesStream>, Status> {
        let (tx, rx) = mpsc::channel(4);
        tokio::spawn(async move {
            for _ in 0..request.get_ref().times {
                let resp = HelloResponse {
                    msg: format!("Hello {}!", request.get_ref().name),
                };
                if tx.send(Ok(resp)).await.is_err() {
                    break;
                }
            }
        });

        Ok(Response::new(Box::pin(
            tokio_stream::wrappers::ReceiverStream::new(rx),
        )))
    }

    async fn say_hello_to_every_one(
        &self,
        req_stream: Request<tonic::Streaming<HelloRequest>>,
    ) -> Result<Response<HelloResponse>, Status> {
        let mut stream = req_stream.into_inner();
        let mut names: Vec<String> = vec![];

        while let Some(request_opt) = stream.next().await {
            let request = request_opt?;
            names.push(request.name)
        }

        let resp = HelloResponse {
            msg: format!("Hello {}!", names.join(", ")),
        };
        Ok(Response::new(resp))
    }

    type SayHelloToEachOneStream =
        Pin<Box<dyn Stream<Item = Result<HelloResponse, Status>> + Send + Sync + 'static>>;

    async fn say_hello_to_each_one(
        &self,
        req_stream: Request<tonic::Streaming<HelloRequest>>,
    ) -> Result<Response<Self::SayHelloToEachOneStream>, Status> {
        let (tx, rx) = mpsc::channel(4);
        tokio::spawn(async move {
            let mut stream = req_stream.into_inner();
            while let Some(request_opt) = stream.next().await {
                let request = match request_opt {
                    Ok(req) => req,
                    Err(_) => break,
                };
                let resp = HelloResponse {
                    msg: format!("Hello {}!", request.name),
                };
                if tx.send(Ok(resp)).await.is_err() {
                    break;
                }
            }
        });

        Ok(Response::new(Box::pin(
            tokio_stream::wrappers::ReceiverStream::new(rx),
        )))
    }
}

