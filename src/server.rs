use tonic::transport::Server;

const HOST: &str = "[::1]";
const PORT: i16 = 6000;

#[tokio::main(flavor = "multi_thread", worker_threads = 10)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use rustGRPC::pb::greeter_server::GreeterServer;
    use rustGRPC::service::MyGreeter;

    let addr = format!("{}:{}", HOST, PORT).parse()?;
    let greeter = MyGreeter::default();

    println!( "starting grpc server on {}:{}", HOST, PORT );
    Server::builder()
        .add_service(GreeterServer::new(greeter))
        .serve(addr)
        .await?;

    Ok(())
}
