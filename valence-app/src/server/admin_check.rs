//! valence-platform's platform admin check, answered by Gauge's `ValenceAdmin` permission.
//!
//! Deletion and iter runs are readable by their requester and by platform admins
//! (`valence_platform::access`). Call [`register_valence_admin_check`] at boot so actors
//! holding `ValenceAdmin` are those admins, and the `/valence` deletion and iter pages show
//! them every run.

use std::sync::Arc;

use async_trait::async_trait;
use valence::{Error, Valence};
use valence_backend::VALENCE_ADMIN_PERMISSION;
use valence_platform::access::{register_platform_admin_check, PlatformAdminCheck};

/// `Ok(true)` when `v`'s actor is System or holds `ValenceAdmin`.
///
/// Uses Gauge's raw walks, which are safe inside a policy evaluator; the typed `actor_can`
/// re-enters ORM privacy and would recurse.
///
/// # Errors
///
/// [`Error::Privacy`] when Gauge's lookup fails.
pub(crate) async fn actor_holds_valence_admin_raw(v: &Valence) -> valence::Result<bool> {
    if v.actor().is_system() {
        return Ok(true);
    }
    gauge::actor_can_raw::actor_can_raw(v, VALENCE_ADMIN_PERMISSION)
        .await
        .map_err(|e| Error::Privacy(format!("ValenceAdmin raw check failed: {e}")))
}

/// [`PlatformAdminCheck`] backed by the `ValenceAdmin` Gauge permission.
#[derive(Debug, Clone, Copy, Default)]
pub struct GaugeValenceAdminCheck;

#[async_trait]
impl PlatformAdminCheck for GaugeValenceAdminCheck {
    async fn is_platform_admin(&self, v: &Valence) -> valence::Result<bool> {
        actor_holds_valence_admin_raw(v).await
    }
}

/// Make actors holding `ValenceAdmin` the platform admins who see and manage every deletion
/// and iter run. Call once at boot, before serving `/valence`.
///
/// Without it, admins see only the runs they started themselves.
///
/// # Examples
///
/// ```rust,ignore
/// valence_app::register_valence_admin_check();
/// ```
pub fn register_valence_admin_check() {
    register_platform_admin_check(Arc::new(GaugeValenceAdminCheck));
}
