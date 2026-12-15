//! Actual framed streams: response growth must not enlarge command admission.
use super::*;
use tokio::io::{duplex, AsyncWriteExt};

#[tokio::test]
async fn response_growth_and_exact_bounds_roundtrip_without_enlarging_requests() {
    for size in [MAX_REQUEST_BYTES + 1, MAX_RESPONSE_BYTES] {
        let reply = "r".repeat(size - 2); // JSON quotes count toward the wire limit.
        let expected = reply.clone();
        let request = "q".repeat(MAX_REQUEST_BYTES - 2);
        let expected_request = request.clone();
        let (client, mut server) = duplex(1024);
        let responder = tokio::spawn(async move {
            let raw = read_bounded(&mut server, MAX_REQUEST_BYTES, "request")
                .await
                .unwrap();
            assert_eq!(
                serde_json::from_slice::<String>(&raw).unwrap(),
                expected_request
            );
            write_response(&mut server, &reply).await.unwrap();
        });
        let actual: String = exchange(client, &request).await.unwrap();
        assert_eq!(actual, expected);
        responder.await.unwrap();
    }
}

#[tokio::test]
async fn oversized_requests_and_server_responses_send_no_frame() {
    let (mut client, mut server) = duplex(1024);
    let error = exchange::<_, _, String>(&mut client, &"x".repeat(MAX_REQUEST_BYTES - 1))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("limit 32768 bytes"));
    assert!(
        tokio::time::timeout(Duration::from_millis(50), server.read_u32_le())
            .await
            .is_err()
    );

    let error = write_response(&mut server, &"x".repeat(MAX_RESPONSE_BYTES - 1))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("limit 65536 bytes"));
    assert!(
        tokio::time::timeout(Duration::from_millis(50), client.read_u32_le())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn zero_or_oversized_headers_are_rejected_before_waiting_for_payload() {
    for (limit, kind) in [
        (MAX_REQUEST_BYTES, "request"),
        (MAX_RESPONSE_BYTES, "response"),
    ] {
        for length in [0, limit + 1] {
            let (mut peer, mut receiver) = duplex(16);
            peer.write_u32_le(length as u32).await.unwrap();
            // Keep the writer open without a body: reading payload first hangs.
            let error = tokio::time::timeout(
                Duration::from_secs(2),
                read_bounded(&mut receiver, limit, kind),
            )
            .await
            .expect("Frame header must be checked before reading/allocating payload")
            .unwrap_err();
            assert!(error
                .to_string()
                .contains(&format!("{kind} frame length {length}")));
        }
    }
}

#[tokio::test]
async fn client_rejects_oversized_reply_header_without_replaying_request() {
    let (mut client, mut server) = duplex(1024);
    let responder = tokio::spawn(async move {
        let request = read_bounded(&mut server, MAX_REQUEST_BYTES, "request")
            .await
            .unwrap();
        assert_eq!(serde_json::from_slice::<String>(&request).unwrap(), "once");
        server
            .write_u32_le((MAX_RESPONSE_BYTES + 1) as u32)
            .await
            .unwrap();
        assert!(
            tokio::time::timeout(Duration::from_millis(50), server.read_u32_le())
                .await
                .is_err(),
            "An invalid reply must not trigger a second command"
        );
    });
    let error = tokio::time::timeout(
        Duration::from_secs(2),
        exchange::<_, _, String>(&mut client, &"once"),
    )
    .await
    .unwrap()
    .unwrap_err();
    assert!(error.to_string().contains("response frame length 65537"));
    responder.await.unwrap();
}

#[tokio::test]
async fn lost_reply_after_request_is_a_typed_timeout() {
    let dir = tempfile::tempdir().unwrap();
    let id = format!("{:08x}-0000-4000-8000-000000000001", std::process::id());
    let address = endpoint(dir.path(), &id).unwrap();
    let mut listener = Listener::bind(&address).unwrap();
    let call =
        call_with_timeout::<_, bool>(&address, std::process::id(), &42u32, Duration::from_secs(1));
    let server = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        assert_eq!(read::<u32>(&mut stream).await.unwrap(), 42);
        // Keep the accepted connection open without replying.
        stream
    };
    let (result, _stream) =
        tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(call, server) })
            .await
            .unwrap();
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
}
