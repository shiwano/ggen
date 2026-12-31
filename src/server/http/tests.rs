use super::*;
use crate::server::usage::Transfers;

#[tokio::test]
async fn a_response_left_unread_ends_its_transfer() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    io::Write::write_all(&mut client, b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let (stream, _) = listener.accept().await.unwrap();
    let transfers = Arc::new(Transfers::default());
    let service = service_fn(|_| {
        let transfer = transfers.begin().unwrap().accept();
        let size = 1 << 30;
        let body = super::stream(io::repeat(0).take(size), size, transfer);
        async { Ok::<_, Infallible>(Response::new(body)) }
    });
    let connection = Connection::new(stream, Duration::from_millis(100));
    let served = hyper::server::conn::http1::Builder::new()
        .serve_connection(TokioIo::new(connection), service);
    let ended = tokio::time::timeout(Duration::from_secs(30), served).await;
    assert!(ended.unwrap().is_err());
    assert_eq!(transfers.count(), (0, 1));
}
