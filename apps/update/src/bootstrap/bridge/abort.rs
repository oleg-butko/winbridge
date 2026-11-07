//! Original abort request memory. No wire/data value grants cleanup authority.
use super::*;
#[cfg(windows)]
pub(in crate::bootstrap::bridge) mod native;

pub(super) fn validate_binding(
    e: &UpdaterBridgeBootstrap,
    envelope: &str,
    b: &UpdaterBridgeAbortBinding,
) -> Result<()> {
    validate_bridge_bootstrap(e)?;
    need(
        uuid(&b.request_id)
            && b.session_id == e.session_id
            && b.launch_id == e.launch_id
            && hash(envelope, 64)
            && b.envelope_sha256 == envelope,
        "Abort changed original session/input/correlation",
    )
}

#[cfg(any(windows, test))]
#[derive(Default)]
pub(super) struct AbortLatch {
    binding: Option<UpdaterBridgeAbortBinding>,
}
#[cfg(any(windows, test))]
impl AbortLatch {
    pub(super) fn pending(&self) -> bool {
        self.binding.is_some()
    }
    pub(super) fn receive(
        &mut self,
        q: &UpdaterBridgeAbortRequest,
    ) -> Result<UpdaterBridgeAbortResult> {
        need(
            matches!(
                q.command,
                UpdaterBridgeAbortCommand::Request {} | UpdaterBridgeAbortCommand::Observe {}
            ),
            "Cleanup requires its own original challenge, not a new abort latch",
        )?;
        if let Some(binding) = &self.binding {
            need(
                binding == &q.binding,
                "Abort changed the original latched request",
            )?;
        } else {
            need(
                q.command == UpdaterBridgeAbortCommand::Request {},
                "Abort observation cannot construct an unissued request",
            )?;
            // BEFORE any reply/await. No cleanup or ordinary authority unlock.
            self.binding = Some(q.binding.clone());
        }
        Ok(UpdaterBridgeAbortResult::Pending {
            binding: self.binding.clone().unwrap(),
        })
    }
}

#[derive(Default)]
pub(super) struct AbortClient {
    request: Option<UpdaterBridgeAbortRequest>,
    pending: bool,
}
impl AbortClient {
    pub(super) fn issued(&self) -> bool {
        self.request.is_some()
    }
    pub(super) fn request(
        &mut self,
        e: &UpdaterBridgeBootstrap,
        envelope: &str,
        token: &str,
        observe: bool,
    ) -> Result<UpdaterBridgeAbortRequest> {
        need(
            hash(token, 64) && crate::sha256(token.as_bytes()) == e.token_sha256,
            "Abort token differs from the original launch",
        )?;
        if self.request.is_none() {
            need(!observe, "No original abort request to observe")?;
            let binding = UpdaterBridgeAbortBinding {
                request_id: uuid::Uuid::new_v4().to_string(),
                session_id: e.session_id.clone(),
                launch_id: e.launch_id.clone(),
                envelope_sha256: envelope.into(),
            };
            validate_binding(e, envelope, &binding)?;
            self.request = Some(UpdaterBridgeAbortRequest {
                bridge_abort_version: UPDATER_BRIDGE_ABORT_CONTRACT,
                binding,
                token: token.into(),
                command: UpdaterBridgeAbortCommand::Request {},
            });
        } else {
            need(
                observe,
                "Original abort already issued; observe without reissue",
            )?;
        }
        let mut q = self.request.as_ref().unwrap().clone();
        validate_binding(e, envelope, &q.binding)?;
        need(q.token == token, "Abort changed the original token")?;
        if observe {
            q.command = UpdaterBridgeAbortCommand::Observe {};
        }
        Ok(q)
    }
    pub(super) fn accept(&mut self, r: UpdaterBridgeAbortResponse) -> Result<()> {
        let q = self
            .request
            .as_ref()
            .ok_or("Unissued abort reply refused")?;
        need(
            r.bridge_abort_version == UPDATER_BRIDGE_ABORT_CONTRACT
                && r.request_id.as_ref() == Some(&q.binding.request_id),
            "Abort reply changed version/correlation",
        )?;
        match r.result {
            UpdaterBridgeAbortResult::Pending { binding } => {
                need(binding == q.binding, "Abort reply changed original binding")?;
                self.pending = true;
                Ok(())
            }
            UpdaterBridgeAbortResult::Rejected { message } => {
                Err(message.chars().take(1000).collect())
            }
            _ => {
                Err("Unsolicited cleanup response cannot replace the original pending abort".into())
            }
        }
    }
    pub(super) fn observation(&self) -> Option<UpdaterBridgeAbortResult> {
        self.pending.then(|| UpdaterBridgeAbortResult::Pending {
            binding: self.request.as_ref().unwrap().binding.clone(),
        })
    }
}

impl AbortClient {
    pub(super) fn binding(&self) -> Option<&UpdaterBridgeAbortBinding> {
        self.request.as_ref().map(|q| &q.binding)
    }
}
impl AbortLatch {
    pub(super) fn binding(&self) -> Option<&UpdaterBridgeAbortBinding> {
        self.binding.as_ref()
    }
}
