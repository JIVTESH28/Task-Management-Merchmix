//! Accepts connections, limits how long a client may take, and stops within a fixed time.

use std::{convert::Infallible, net::SocketAddr, pin::pin, time::Duration};

use axum::{Router, body::Body, extract::ConnectInfo};
use hyper::{Request, body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::{
    net::{TcpListener, TcpStream},
    time::{sleep, timeout},
};
use tokio_util::{sync::CancellationToken, task::TaskTracker};
use tower::ServiceExt;

/// Pause after a failed accept, such as when the process has no free file descriptors.
const ACCEPT_RETRY_WAIT: Duration = Duration::from_millis(100);

/// Time limits for connections.
#[derive(Clone, Copy)]
pub struct Limits {
    /// How long a client may take to send its request headers.
    pub header_read: Duration,
    /// How long open requests may run on after the stop signal.
    pub finish: Duration,
}

/// Serves the app until `stop` resolves, then closes every connection within the limit.
pub async fn serve(
    listener: TcpListener,
    app: Router,
    limits: Limits,
    stop: impl Future<Output = ()>,
) {
    let connections = TaskTracker::new();
    let finishing = CancellationToken::new();
    let aborting = CancellationToken::new();
    let mut stop = pin!(stop);
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            () = &mut stop => break,
        };
        match accepted {
            Ok((stream, address)) => {
                let work =
                    serve_connection(stream, address, app.clone(), limits, finishing.clone());
                let aborting = aborting.clone();
                connections.spawn(async move { aborting.run_until_cancelled(work).await });
            }
            Err(error) => {
                tracing::warn!(%error, "cannot accept a connection");
                sleep(ACCEPT_RETRY_WAIT).await;
            }
        }
    }
    drop(listener);
    finishing.cancel();
    connections.close();
    if timeout(limits.finish, connections.wait()).await.is_err() {
        tracing::warn!(open = connections.len(), "closing unfinished connections");
        aborting.cancel();
        connections.wait().await;
    }
}

/// Serves one connection. After `finishing`, it ends once the current request is answered.
async fn serve_connection(
    stream: TcpStream,
    address: SocketAddr,
    app: Router,
    limits: Limits,
    finishing: CancellationToken,
) {
    if let Err(error) = stream.set_nodelay(true) {
        tracing::debug!(%error, "cannot disable write delays");
    }
    let service = service_fn(move |request: Request<Incoming>| {
        let mut request = request.map(Body::new);
        request.extensions_mut().insert(ConnectInfo(address));
        let app = app.clone();
        async move { Ok::<_, Infallible>(app.oneshot(request).await.unwrap_or_else(|e| match e {})) }
    });
    let mut connection = pin!(
        http1::Builder::new()
            .timer(TokioTimer::new())
            .header_read_timeout(limits.header_read)
            .serve_connection(TokioIo::new(stream), service)
    );
    let result = tokio::select! {
        result = connection.as_mut() => result,
        () = finishing.cancelled() => {
            connection.as_mut().graceful_shutdown();
            connection.await
        }
    };
    if let Err(error) = result {
        tracing::debug!(%error, "connection ended early");
    }
}
