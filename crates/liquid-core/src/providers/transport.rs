//! Separate connection reuse from request admission. A lease lasts through body consumption.
use super::*;
use std::collections::VecDeque;

const MAX_POOLS: usize = 64;
const PER_ORIGIN: usize = 4;
const PER_ACCOUNT: usize = 2;

#[derive(Clone, Eq, PartialEq)]
struct Scope {
    origin: String,
    session: Option<(Uuid, Uuid)>,
    media: bool,
}

struct Pool {
    scope: Scope,
    client: Client,
    active: usize,
}

#[derive(Clone, Default)]
pub(super) struct Transports(Arc<Mutex<VecDeque<Pool>>>);

pub(super) struct Lease {
    pools: Transports,
    scope: Scope,
    pub client: Client,
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Ok(mut pools) = self.pools.0.lock()
            && let Some(pool) = pools.iter_mut().find(|p| p.scope == self.scope)
        {
            pool.active -= 1;
        }
    }
}

impl Transports {
    pub fn acquire(&self, origin: &str, session: Option<(Uuid, Uuid)>) -> Result<Lease, Problem> {
        self.reserve(origin, session, false)
    }
    pub fn media(&self, origin: &str, session: (Uuid, Uuid)) -> Result<Lease, Problem> {
        self.reserve(origin, Some(session), true)
    }
    fn reserve(
        &self,
        origin: &str,
        session: Option<(Uuid, Uuid)>,
        media: bool,
    ) -> Result<Lease, Problem> {
        let scope = Scope {
            origin: origin.to_owned(),
            session,
            media,
        };
        let mut pools = self.0.lock().map_err(|_| overloaded())?;
        if pools.iter().map(|p| p.active).sum::<usize>() >= 8 {
            return Err(overloaded());
        }
        let mut account_total = 0;
        let mut origin_total = 0;
        for pool in pools.iter().filter(|p| p.scope.origin == origin) {
            origin_total += pool.active;
            if pool.scope.session.map(|s| s.0) == session.map(|s| s.0) {
                account_total += pool.active;
            }
        }
        if origin_total >= PER_ORIGIN || account_total >= PER_ACCOUNT {
            return Err(overloaded());
        }
        let mut pool = match pools.iter().position(|p| p.scope == scope) {
            Some(i) => pools.remove(i).ok_or_else(overloaded)?,
            None => {
                if pools.len() == MAX_POOLS {
                    let idle = pools
                        .iter()
                        .position(|p| p.active == 0)
                        .ok_or_else(overloaded)?;
                    pools.remove(idle);
                }
                let builder = Client::builder()
                    .redirect(reqwest::redirect::Policy::none())
                    .no_proxy()
                    .pool_idle_timeout(Duration::from_secs(20))
                    .pool_max_idle_per_host(PER_ACCOUNT)
                    .connect_timeout(Duration::from_secs(3))
                    .user_agent("Liquid-provider/1");
                let client = if media {
                    builder.read_timeout(Duration::from_secs(20))
                } else {
                    builder.timeout(Duration::from_secs(7))
                }
                .build()
                .map_err(|_| invalid())?;
                Pool {
                    scope: scope.clone(),
                    client,
                    active: 0,
                }
            }
        };
        pool.active += 1;
        let client = pool.client.clone();
        pools.push_back(pool);
        Ok(Lease {
            pools: self.clone(),
            scope,
            client,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes_bound_active_leases_across_rotations_and_evict_idle_pools() {
        let pools = Transports::default();
        let user = Uuid::new_v4();
        let mut leases = Vec::new();
        for session in [
            None,
            None,
            Some((user, Uuid::new_v4())),
            Some((user, Uuid::new_v4())),
        ] {
            leases.push(pools.acquire("https://one.example", session).unwrap());
        }
        assert!(pools.acquire("https://one.example", None).is_err());
        assert!(
            pools
                .acquire(
                    "https://one.example",
                    Some((Uuid::new_v4(), Uuid::new_v4()))
                )
                .is_err()
        );
        leases.pop();
        assert!(pools.acquire("https://one.example", None).is_err());
        let other = pools.acquire("https://two.example", None).unwrap();
        drop(leases);
        for i in 0..MAX_POOLS + 2 {
            drop(
                pools
                    .acquire(&format!("https://{i}.example"), None)
                    .unwrap(),
            );
        }
        assert_eq!(pools.0.lock().unwrap().len(), MAX_POOLS);
        assert!(
            pools
                .0
                .lock()
                .unwrap()
                .iter()
                .any(|p| p.scope == other.scope)
        );
    }
}
