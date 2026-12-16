//! Módulos del Registry. `rdd g module <nombre>` inserta aquí su declaración.

pub mod entities;
pub mod federation;
pub mod keysets;
pub mod manifests;
// rdd:mods

/// Utilidades solo para pruebas unitarias del dominio y la aplicación (sin tokio).
#[cfg(test)]
pub(crate) mod testing {
    use std::future::Future;
    use std::pin::pin;
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};

    struct Noop;
    impl Wake for Noop {
        fn wake(self: Arc<Self>) {}
    }

    /// Ejecuta un futuro que no espera E/S real (los fakes de las pruebas resuelven de inmediato).
    pub fn block_on<F: Future>(fut: F) -> F::Output {
        let waker = Waker::from(Arc::new(Noop));
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(fut);
        loop {
            if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
                return v;
            }
        }
    }
}
