//! Wall time for civil policy; waiting and transfer durations use Instant.
use liquid_protocol::Problem;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Default)]
pub(crate) enum Clock {
    #[default]
    System,
    #[cfg(any(test, feature = "bench-fixtures"))]
    Controlled(std::sync::Arc<std::sync::atomic::AtomicI64>),
}

impl Clock {
    pub(crate) fn now_ms(&self) -> Result<i64, Problem> {
        match self {
            Self::System => utc_now_ms(),
            #[cfg(any(test, feature = "bench-fixtures"))]
            Self::Controlled(value) => Ok(value.load(std::sync::atomic::Ordering::SeqCst)),
        }
    }
    pub(crate) fn schedule_interval(&self) -> std::time::Duration {
        match self {
            Self::System => std::time::Duration::from_secs(30),
            #[cfg(any(test, feature = "bench-fixtures"))]
            Self::Controlled(_) => std::time::Duration::from_millis(250),
        }
    }
}

pub(crate) fn utc_now_ms() -> Result<i64, Problem> {
    let value = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => i128::try_from(duration.as_millis()).ok(),
        Err(error) => i128::try_from(error.duration().as_millis())
            .ok()
            .map(|n| -n),
    };
    value.and_then(|n| i64::try_from(n).ok()).ok_or_else(|| {
        Problem::new(
            "schedule_clock_invalid",
            "El reloj del equipo no puede representarse como un instante UTC",
            "Revisa la fecha del equipo; se conserva el horario sin deducir un efecto",
        )
    })
}
