use std::error::Error;

use tonic::transport::Server;
use tonic::Request;

use rustGRPC::pb::greeter_client::GreeterClient;
use rustGRPC::pb::greeter_server::GreeterServer;
use rustGRPC::pb::HelloRequest;
use rustGRPC::service::MyGreeter;

async fn spawn_test_server() -> Result<(String, tokio::task::JoinHandle<()>), Box<dyn Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let incoming = tokio_stream::wrappers::TcpListenerStream::new(listener);

    let handle = tokio::spawn(async move {
        Server::builder()
            .add_service(GreeterServer::new(MyGreeter::default()))
            .serve_with_incoming(incoming)
            .await
            .expect("test server failed");
    });

    Ok((format!("http://{}", addr), handle))
}

async fn connect_with_retry(endpoint: &str) -> Result<GreeterClient<tonic::transport::Channel>, Box<dyn Error>> {
    for _ in 0..10 {
        match GreeterClient::connect(endpoint.to_string()).await {
            Ok(client) => return Ok(client),
            Err(_) => tokio::time::sleep(std::time::Duration::from_millis(50)).await,
        }
    }

    let client = GreeterClient::connect(endpoint.to_string()).await?;
    Ok(client)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unary_say_hello_returns_expected_message() -> Result<(), Box<dyn Error>> {
    let (endpoint, server_handle) = spawn_test_server().await?;
    let mut client = connect_with_retry(&endpoint).await?;

    let response = client
        .say_hello(Request::new(HelloRequest {
            name: "Alice".to_string(),
            times: 0,
        }))
        .await?
        .into_inner();

    assert_eq!(response.msg, "Hello Alice!");

    server_handle.abort();
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn server_streaming_say_hello_n_times_emits_requested_count() -> Result<(), Box<dyn Error>> {
    let (endpoint, server_handle) = spawn_test_server().await?;
    let mut client = connect_with_retry(&endpoint).await?;

    let mut stream = client
        .say_hello_n_times(Request::new(HelloRequest {
            name: "Bob".to_string(),
            times: 3,
        }))
        .await?
        .into_inner();

    let mut received = vec![];
    while let Some(item) = stream.message().await? {
        received.push(item.msg);
    }

    assert_eq!(received, vec!["Hello Bob!", "Hello Bob!", "Hello Bob!"]);

    server_handle.abort();
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn client_streaming_say_hello_to_every_one_aggregates_names() -> Result<(), Box<dyn Error>> {
    let (endpoint, server_handle) = spawn_test_server().await?;
    let mut client = connect_with_retry(&endpoint).await?;

    let names = vec!["Ana", "Bruno", "Carla"];
    let stream = async_stream::stream! {
        for name in names {
            yield HelloRequest {
                name: name.to_string(),
                times: 0,
            };
        }
    };

    let response = client
        .say_hello_to_every_one(Request::new(stream))
        .await?
        .into_inner();

    assert_eq!(response.msg, "Hello Ana, Bruno, Carla!");

    server_handle.abort();
    Ok(())
}

