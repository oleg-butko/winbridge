// Generated from crates/protocol by npm run generate:contracts. Do not edit.
export type UpdaterBridgeOpeningCleanupV2Challenge = { challengeId: string, closingId: string, abort: UpdaterBridgeAbortBinding, creationSha256: string, updater: SupervisorProcess, updaterJournalSchema: number, opening: KeeperBridgeOpeningReceiptV2, };
export type UpdaterBridgeOpeningCleanupV2Confirmation = { challengeSha256: string, observationId: string, observedAtMs: number, worker: SupervisorWorkerBinding, };
export type UpdaterBridgeOpeningCleanupV2Request = { bridgeOpeningCleanupV2Version: number, requestId: string, abort: UpdaterBridgeAbortBinding, creationSha256: string, tokenSha256: string, command: UpdaterBridgeOpeningCleanupV2Command, };
export type UpdaterBridgeOpeningCleanupV2Response = { bridgeOpeningCleanupV2Version: number, requestId: string | null, result: UpdaterBridgeOpeningCleanupV2Result, };
export type UpdaterBridgeOpeningCleanupV2Command = { "action": "prepare", } | { "action": "observe", challengeSha256: string | null, } | { "action": "confirm", confirmation: UpdaterBridgeOpeningCleanupV2Confirmation, };
export type UpdaterBridgeOpeningCleanupV2Result = { "kind": "status", challenge: UpdaterBridgeOpeningCleanupV2Challenge | null, confirmation: UpdaterBridgeOpeningCleanupV2Confirmation | null, } | { "kind": "rejected", message: string, };
export type UpdaterBridgeReentryReady = { bridgeReentryReadyVersion: number, creation: KeeperBridgeReentryCreationEvidence, original: UpdaterBridgeReady, };
export type UpdaterBridgeReentryReadyRequest = { bridgeReentryReadyVersion: number, requestId: string, sessionId: string, launchId: string, creationSha256: string, tokenSha256: string, };
export type UpdaterBridgeReentryReadyResponse = { bridgeReentryReadyVersion: number, requestId: string | null, result: UpdaterBridgeReentryReadyResult, };
export type UpdaterBridgeReentryReadyResult = { "kind": "ready", evidence: UpdaterBridgeReentryReady, } | { "kind": "rejected", message: string, };
export type UpdaterBridgeReentryAbortRequest = { bridgeReentryAbortVersion: number, creationSha256: string, original: UpdaterBridgeAbortRequest, };
export type UpdaterBridgeReentryAbortResponse = { bridgeReentryAbortVersion: number, creationSha256: string, original: UpdaterBridgeAbortResponse, };
export type WorkerBridgeReentryAuthorizationRequest = { workerBridgeReentryAuthorizationVersion: number, requestId: string, binding: SupervisorWorkerBinding, creation: KeeperBridgeReentryCreationEvidence, tokenSha256: string, };
export type WorkerBridgeReentryAuthorizationEvidence = { worker: SupervisorWorkerBinding, creation: KeeperBridgeReentryCreationEvidence, };
export type WorkerBridgeReentryAuthorizationResponse = { workerBridgeReentryAuthorizationVersion: number, requestId: string | null, result: WorkerBridgeReentryAuthorizationResult, };
export type WorkerBridgeReentryAuthorizationResult = { "kind": "authorized", evidence: WorkerBridgeReentryAuthorizationEvidence, } | { "kind": "rejected", message: string, };
export type WorkerBridgeAuthorizationRequest = { workerBridgeAuthorizationVersion: number, requestId: string, binding: SupervisorWorkerBinding, creation: KeeperCreationEvidence, tokenSha256: string, };
export type WorkerBridgeAuthorizationEvidence = { worker: SupervisorWorkerBinding, creation: KeeperCreationEvidence, keeperOwnerId: string, keeperOwnerEpoch: number, originalJournalSchema: number, };
export type WorkerBridgeAuthorizationResponse = { workerBridgeAuthorizationVersion: number, requestId: string | null, result: WorkerBridgeAuthorizationResult, };
export type WorkerBridgeAuthorizationResult = { "kind": "authorized", evidence: WorkerBridgeAuthorizationEvidence, } | { "kind": "rejected", message: string, };
export type KeeperCreationRequest = { keeperCreationVersion: number, requestId: string, binding: KeeperBinding, command: KeeperCreationCommand, };
export type KeeperCreationResponse = { keeperCreationVersion: number, requestId: string | null, result: KeeperCreationResult, };
export type KeeperCreationEvidence = { sessionId: string, launchId: string, ticketSha256: string, envelopeSha256: string, process: SupervisorProcess, expiresAtMs: number, image: KeeperLaunchFile, config: KeeperLaunchFile, excludedJob: string, predecessor: SupervisorProcess | null, };
export type KeeperCreationCommand = { "action": "probe", } | { "action": "attest", sessionId: string, launchId: string, envelopeSha256: string, tokenSha256: string, };
export type KeeperCreationResult = { "kind": "available", } | { "kind": "attested", evidence: KeeperCreationEvidence, } | { "kind": "rejected", message: string, };
export type UpdaterBridgeBootstrap = { contractVersion: number, sessionId: string, launchId: string, request: UpdateRequest, worker: SupervisorWorkerBinding, keeper: KeeperBinding, keeperOwnerId: string, keeperOwnerEpoch: number, predecessor: SupervisorProcess | null, originalJournalSchema: number, updaterJournalSchema: number, updaterDescriptor: ArtifactDescriptor, updaterBuildFlavor: UpdaterBuildFlavor, image: KeeperLaunchFile, updaterConfig: KeeperLaunchFile, workerConfig: KeeperLaunchFile, excludedJob: string, tokenSha256: string, preparedAtMs: number, startupDeadlineAtMs: number, };
export type UpdaterBridgeReady = { bridgeReadyVersion: number, creation: KeeperCreationEvidence, worker: SupervisorWorkerBinding, request: UpdateRequest, originalOwnerId: string, originalOwnerEpoch: number, fromSchema: number, toSchema: number, ownerId: string, ownerEpoch: number, updateId: string, admittedAtMs: number, };
export type UpdaterBridgeReadyRequest = { bridgeReadyVersion: number, requestId: string, sessionId: string, launchId: string, tokenSha256: string, };
export type UpdaterBridgeReadyResponse = { bridgeReadyVersion: number, requestId: string | null, result: UpdaterBridgeReadyResult, };
export type UpdaterBridgeReadyResult = { "kind": "ready", evidence: UpdaterBridgeReady, } | { "kind": "rejected", message: string, };
export type UpdaterBridgeHandoffBinding = { requestId: string, sessionId: string, launchId: string, readySha256: string, tokenSha256: string, keeper: KeeperLaunchStatus, };
export type UpdaterBridgeHandoffRequest = { bridgeHandoffVersion: number, binding: UpdaterBridgeHandoffBinding, command: UpdaterBridgeHandoffCommand, };
export type UpdaterBridgeHandoffReceipt = { binding: UpdaterBridgeHandoffBinding, ready: UpdaterBridgeReady, committedAtMs: number, };
export type UpdaterBridgeHandoffResponse = { bridgeHandoffVersion: number, requestId: string | null, result: UpdaterBridgeHandoffResult, };
export type UpdaterBridgeHandoffCommand = "commit" | "observe";
export type UpdaterBridgeHandoffResult = { "kind": "committed", receipt: UpdaterBridgeHandoffReceipt, } | { "kind": "pending", } | { "kind": "rejected", message: string, };
export type UpdaterBridgeActionBinding = { actionId: string, handoffRequestId: string, sessionId: string, launchId: string, updateId: string, ownerId: string, ownerEpoch: number, rootRevision: number, family: UpdaterBridgeActionFamily, inputSha256: string, };
export type UpdaterBridgeActionFamily = "runtime_baseline";
export type UpdaterBridgeActionApproval = { action: UpdaterBridgeActionBinding, loadedWorker: LoadedWorkerIdentity, approvedAtMs: number, };
export type UpdaterBridgeControlRequest = { bridgeControlVersion: number, handoff: UpdaterBridgeHandoffBinding, token: string, command: UpdaterBridgeControlCommand, };
export type UpdaterBridgeControlCommand = { "kind": "propose", } | { "kind": "approve", action: UpdaterBridgeActionBinding, loadedWorker: LoadedWorkerIdentity, } | { "kind": "observe", action: UpdaterBridgeActionBinding, };
export type UpdaterBridgeControlResponse = { bridgeControlVersion: number, handoffRequestId: string, result: UpdaterBridgeControlResult, };
export type UpdaterBridgeControlResult = { "kind": "proposed", action: UpdaterBridgeActionBinding, } | { "kind": "approved", approval: UpdaterBridgeActionApproval, } | { "kind": "baseline_unconfirmed", approval: UpdaterBridgeActionApproval, message: string, } | { "kind": "baseline_captured", approval: UpdaterBridgeActionApproval, baseline: RuntimeBaselineView, } | { "kind": "rejected", message: string, };
export type UpdaterBridgeAbortBinding = { requestId: string, sessionId: string, launchId: string, envelopeSha256: string, };
export type UpdaterBridgeAbortRequest = { bridgeAbortVersion: number, binding: UpdaterBridgeAbortBinding, token: string, command: UpdaterBridgeAbortCommand, };
export type UpdaterBridgeAbortCommand = { "kind": "request", } | { "kind": "observe", } | { "kind": "prepare_cleanup", } | { "kind": "observe_cleanup", } | { "kind": "confirm_worker", confirmation: UpdaterBridgeAbortWorkerConfirmation, };
export type UpdaterBridgeAbortResponse = { bridgeAbortVersion: number, requestId: string | null, result: UpdaterBridgeAbortResult, };
export type UpdaterBridgeAbortResult = { "kind": "pending", binding: UpdaterBridgeAbortBinding, } | { "kind": "cleanup_prepared", challenge: UpdaterBridgeAbortCleanupChallenge, } | { "kind": "worker_confirmed", confirmation: UpdaterBridgeAbortWorkerConfirmation, } | { "kind": "rejected", message: string, };
export type UpdaterBridgeAbortCleanupChallenge = { challengeId: string, abort: UpdaterBridgeAbortBinding, updater: SupervisorProcess, subject: UpdaterBridgeAbortCleanupSubject, };
export type UpdaterBridgeAbortCleanupSubject = { "kind": "no_sql_attempt", } | { "kind": "before_source", updateId: string, ownerId: string, ownerEpoch: number, updaterJournalSchema: number, intentSha256: string, };
export type UpdaterBridgeAbortWorkerConfirmation = { challengeSha256: string, observationId: string, observedAtMs: number, lease: UpdaterBridgeAbortLeaseRelease | null, };
export type UpdaterBridgeAbortLeaseRelease = { before: WorkerUpdateLease, command: WorkerUpdateCommand, releasedRevision: number, releasedAtMs: number, releasedReason: string, receiptSha256: string, };
export type KeeperBridgeClosingBinding = { sessionId: string, launchId: string, ticketSha256: string, envelopeSha256: string, abortRequestId: string, };
export type KeeperBridgeClosingReport = { closingId: string, creation: KeeperCreationEvidence, abort: UpdaterBridgeAbortBinding,
/**
 * Historical parent only; NoSqlAttempt makes no current DB-owner claim.
 */
originalOwnerId: string, originalOwnerEpoch: number, originalJournalSchema: number, tokenSha256: string, subject: KeeperBridgeClosingSubject, };
export type KeeperBridgeClosingSubject = { "kind": "no_sql_attempt", workerConfirmationSha256: string, } | { "kind": "before_source_aborted", updateId: string, ownerId: string, ownerEpoch: number, updaterJournalSchema: number, abortRecordSha256: string, rootRecordSha256: string, workerConfirmationSha256: string, };
export type KeeperBridgeClosingRequest = { keeperBridgeClosingVersion: number, requestId: string, binding: KeeperBinding, command: KeeperBridgeClosingCommand, };
export type KeeperBridgeClosingCommand = { "kind": "report", report: KeeperBridgeClosingReport, } | { "kind": "observe", closing: KeeperBridgeClosingBinding, reportSha256: string | null, };
export type KeeperBridgeClosingResponse = { keeperBridgeClosingVersion: number, requestId: string | null, result: KeeperBridgeClosingResult, };
export type KeeperBridgeClosingObservation = { report: KeeperBridgeClosingReport, reportSha256: string, normalExitObserved: boolean, reason: string | null, };
export type KeeperBridgeClosingResult = { "kind": "status", observation: KeeperBridgeClosingObservation | null, } | { "kind": "rejected", message: string, };
export type KeeperBridgeOwnerStampV2 = { ownerId: string, ownerEpoch: number, journalSchema: number, };
export type KeeperBridgeOpeningReceiptV2 = { installationId: string, scopeSha256: string, before: KeeperBridgeOwnerStampV2, current: KeeperBridgeOwnerStampV2, phase: KeeperBridgeOpeningPhaseV2, beforeHistorySha256: string, currentHistorySha256: string, };
export type KeeperBridgeOpeningPhaseV2 = "unchanged" | "migrated" | "claimed";
export type KeeperBridgeClosingOriginV2 = { "kind": "initial", } | { "kind": "reentry", creationSha256: string, previous: KeeperBridgeClosingBinding, previousReportSha256: string, };
export type KeeperBridgeClosingV2Report = { closingId: string, creation: KeeperCreationEvidence, origin: KeeperBridgeClosingOriginV2,
/**
 * Immutable selected parent, distinct from opening.before/current.
 */
originalOwner: KeeperBridgeOwnerStampV2, updaterJournalSchema: number, abort: UpdaterBridgeAbortBinding, tokenSha256: string, subject: KeeperBridgeClosingV2Subject, };
export type KeeperBridgeClosingV2Subject = { "kind": "no_owner_write", sqlAttempted: boolean, workerConfirmationSha256: string, } | { "kind": "opened_without_admission", opening: KeeperBridgeOpeningReceiptV2, workerConfirmationSha256: string, } | { "kind": "before_source_aborted", updateId: string, owner: KeeperBridgeOwnerStampV2, abortRecordSha256: string, rootRecordSha256: string, workerConfirmationSha256: string, };
export type KeeperBridgeClosingV2Request = { keeperBridgeClosingV2Version: number, requestId: string, binding: KeeperBinding, command: KeeperBridgeClosingV2Command, };
export type KeeperBridgeClosingV2Command = { "action": "report", report: KeeperBridgeClosingV2Report, } | { "action": "observe", closing: KeeperBridgeClosingBinding, reportSha256: string | null, };
export type KeeperBridgeClosingV2Response = { keeperBridgeClosingV2Version: number, requestId: string | null, result: KeeperBridgeClosingV2Result, };
export type KeeperBridgeClosingV2Result = { "kind": "status", observation: KeeperBridgeClosingV2Observation | null, } | { "kind": "rejected", message: string, };
export type KeeperBridgeClosingV2Observation = { report: KeeperBridgeClosingV2Report, reportSha256: string, normalExitObserved: boolean, reason: string | null, };
export type KeeperBridgeReentryTicket = { launch: KeeperBridgeLaunchTicket, previous: KeeperBridgeClosingBinding, previousReportSha256: string, };
export type KeeperBridgeCurrentOwner = { ownerId: string, ownerEpoch: number, journalSchema: number,
/**
 * Last actual SQL-owner closing. A later no-SQL child cannot replace it.
 */
sqlClosing: KeeperBridgeClosingReport | null, };
export type KeeperBridgeReentryStatus = { launch: KeeperLaunchStatus, previous: KeeperBridgeClosingBinding, previousReportSha256: string, currentOwner: KeeperBridgeCurrentOwner, };
export type KeeperBridgeReentryRequest = { keeperBridgeReentryVersion: number, requestId: string, binding: KeeperBinding, command: KeeperBridgeReentryCommand, };
export type KeeperBridgeReentryCommand = { "action": "start", ticket: KeeperBridgeReentryTicket, } | { "action": "observe", launchId: string, ticketSha256: string, };
export type KeeperBridgeReentryResponse = { keeperBridgeReentryVersion: number, requestId: string | null, result: KeeperBridgeReentryResult, };
export type KeeperBridgeReentryResult = { "kind": "status", status: KeeperBridgeReentryStatus, } | { "kind": "rejected", message: string, };
export type UpdaterBridgeReentrySupport = { schemaVersion: number, kind: string, queryContract: number, descriptor: ArtifactDescriptor, process: SupervisorProcess, buildFlavor: UpdaterBuildFlavor, updaterJournalSchema: number, reentryContract: number | null, };
export type UpdaterBridgeReentryBootstrap = { reentryVersion: number, original: UpdaterBridgeBootstrap, previous: KeeperBridgeClosingBinding, previousReportSha256: string, };
export type KeeperBridgeReentryCreationRequest = { keeperBridgeReentryCreationVersion: number, requestId: string, binding: KeeperBinding, command: KeeperBridgeReentryCreationCommand, };
export type KeeperBridgeReentryCreationCommand = { "action": "probe", } | { "action": "attest", sessionId: string, launchId: string, envelopeSha256: string, tokenSha256: string, };
export type KeeperBridgeReentryCreationEvidence = { originalOwnerId: string, originalOwnerEpoch: number, originalJournalSchema: number, reentry: KeeperBridgeReentryStatus, creation: KeeperCreationEvidence, };
export type KeeperBridgeReentryCreationResponse = { keeperBridgeReentryCreationVersion: number, requestId: string | null, result: KeeperBridgeReentryCreationResult, };
export type KeeperBridgeReentryCreationResult = { "kind": "available", } | { "kind": "attested", evidence: KeeperBridgeReentryCreationEvidence, } | { "kind": "rejected", message: string, };
export type KeeperBridgeLaunchTicket = { sessionId: string, launchId: string, image: KeeperLaunchFile, config: KeeperLaunchFile, envelope: KeeperLaunchFile, stdoutIdentity: string, stderrIdentity: string, token: string, excludedJob: string, predecessor: SupervisorProcess | null, preparedAtMs: number, startupDeadlineAtMs: number, };
export type KeeperBridgeLaunchRequest = { keeperBridgeLaunchVersion: number, requestId: string, binding: KeeperBinding, command: KeeperBridgeLaunchCommand, };
export type KeeperBridgeLaunchCommand = { "action": "probe", } | { "action": "start", ticket: KeeperBridgeLaunchTicket, } | { "action": "observe", launchId: string, ticketSha256: string, } | { "action": "confirm_ready", launchId: string, ticketSha256: string, process: SupervisorProcess, };
export type KeeperBridgeLaunchResponse = { keeperBridgeLaunchVersion: number, requestId: string | null, result: KeeperBridgeLaunchResult, };
export type KeeperBridgeLaunchResult = { "kind": "available", predecessor: SupervisorProcess | null, } | { "kind": "status", status: KeeperLaunchStatus, } | { "kind": "rejected", message: string, };
export type KeeperLaunchFile = { sha256: string, bytes: number, fileIdentity: string, };
export type KeeperLaunchTicket = { updateId: string, launchId: string, image: KeeperLaunchFile, config: KeeperLaunchFile, stdoutIdentity: string, stderrIdentity: string, token: string, excludedJob: string, predecessor: SupervisorProcess | null, preparedAtMs: number, startupDeadlineAtMs?: number | null, };
export type KeeperLaunchRequest = { keeperLaunchVersion: number, requestId: string, binding: KeeperBinding, command: KeeperLaunchCommand, };
export type KeeperLaunchResponse = { keeperLaunchVersion: number, requestId: string | null, result: KeeperLaunchResult, };
export type KeeperLaunchCommand = { "action": "start", ticket: KeeperLaunchTicket, } | { "action": "observe", launchId: string, ticketSha256: string, } | { "action": "confirm_ready", launchId: string, ticketSha256: string, process: SupervisorProcess, };
export type KeeperLaunchResult = { "kind": "status", status: KeeperLaunchStatus, } | { "kind": "rejected", message: string, };
export type KeeperLaunchStatus = { launchId: string, ticketSha256: string, phase: KeeperLaunchPhase, process: SupervisorProcess | null, expiresAtMs: number, reason: string | null, };
export type KeeperLaunchPhase = "preparing" | "created" | "ready_confirmed" | "failed" | "indeterminate" | "exited";
export type KeeperProbeRequest = { keeperProbeVersion: number, requestId: string, binding: KeeperBinding, };
export type KeeperDiscoveryRequest = { keeperDiscoveryVersion: number, requestId: string, binding: KeeperBinding, };
export type KeeperDiscoveryResponse = { keeperDiscoveryVersion: number, requestId: string | null, result: KeeperProbeResult, };
export type UpdaterBootstrapSupport = { schemaVersion: number, kind: string, queryContract: number, descriptor: ArtifactDescriptor, process: SupervisorProcess, buildFlavor: UpdaterBuildFlavor, updaterJournalSchema: number, keeperLaunchContract: number | null,
/**
 * Original same-SDK admission/Ready/Handoff; not a migration bridge.
 */
sameSchemaBootstrapContract: number | null, futureSchemaBridgeContract: number | null, };
export type DesktopLifecycleSupport = { schemaVersion: number, kind: string, queryContract: number, descriptor: ArtifactDescriptor, process: SupervisorProcess,
/**
 * Windows runtime lifetime registration. Existing process exit is separate.
 */
launchLeaseContract: number | null,
/**
 * None until authenticated external save/exit control is implemented.
 */
prepareExitContract: number | null, };
export type DesktopSessionHello = { contractVersion: number, challenge: string, };
export type DesktopSessionBinding = { sessionId: string, process: SupervisorProcess, descriptor: ArtifactDescriptor, runtimeDirectory: string, runtimeIdentity: string, };
export type DesktopSessionReply = { contractVersion: number, challenge: string, session: DesktopSessionBinding, };
export type DesktopExitReserveSpec = { requestId: string, deadlineAtMs: number, origin: WorkerUpdateControlRequest, };
export type DesktopExitBrokerCommand = { "kind": "reserve", "data": { spec: DesktopExitReserveSpec, } } | { "kind": "observe", "data": { spec: DesktopExitReserveSpec, } } | { "kind": "inspect", "data": { requestId: string, correlation: string, sessionId: string, } } | { "kind": "retire", "data": { requestId: string, correlation: string, } };
export type DesktopExitBrokerRequest = { contractVersion: number, command: DesktopExitBrokerCommand, };
export type DesktopExitReservationState = "binding" | "bound" | "failed" | "retired";
export type DesktopExitReservation = { request: DesktopExitReserveSpec, correlation: string, state: DesktopExitReservationState, desktop: DesktopSessionBinding | null, error: string | null, };
export type DesktopExitBrokerOutcome = { "kind": "observation", "data": { reservation: DesktopExitReservation, } } | { "kind": "error", "data": { message: string, } };
export type DesktopExitBrokerReply = { contractVersion: number, worker: SupervisorWorkerBinding, outcome: DesktopExitBrokerOutcome, };
export type KeeperProbeResponse = { keeperProbeVersion: number, requestId: string | null, result: KeeperProbeResult, };
export type KeeperProbeResult = { "kind": "observed", binding: KeeperBinding, observedAtMs: number, } | { "kind": "rejected", message: string, };
export type KeeperControlRequest = { keeperControlVersion: number, updateId: string, launchId: string, requestId: string, expectedCoordinatorRevision: number, token: string, command: KeeperControlCommand, };
export type KeeperControlResponse = { keeperControlVersion: number, updateId: string, launchId: string, requestId: string | null, result: KeeperControlResult, };
export type KeeperControlCommand = "retire_coordinator" | "observe" | "retry_writer_close";
export type KeeperControlResult = { "kind": "status", status: KeeperStatus, } | { "kind": "busy", message: string, } | { "kind": "rejected", message: string, };
export type KeeperStatus = { phase: KeeperPhase, binding: KeeperBinding | null, roleSelectionKnown: boolean, writerClosed: boolean, authorityReleased: boolean, originalCustodyHeld: boolean | null, workerAlive: boolean | null, jobTreeEmpty: boolean | null, stdoutTail: string, stderrTail: string, outputIncomplete: boolean | null, readersFinished: boolean | null, reason: string | null, };
export type KeeperBinding = { updateId: string, launchId: string, coordinator: SupervisorProcess, worker: SupervisorProcess, jobName: string, generation: string, context: RequestContext, finalizationCommandId: string, finalizationCommandSha256: string, selectionSha256: string | null, };
export type KeeperPhase = "not_selected" | "preparing" | "unconfirmed" | "keeper" | "worker_exited";
export type ActivationFinalizationView = { phase: ActivationFinalizationPhase, commandId: string | null, durablePhase: ActivationFinalizationDurablePhase | null, residentProcess: SupervisorProcess | null, processAlive: boolean | null, originalCustodyHeld: boolean | null, verificationPinsRetired: boolean | null, deliveryAttempted: boolean | null, interruptedReplyPrefix: Array<number> | null, observation: ActivationFinalizationObservation | null, stdoutTail: string, stderrTail: string, outputIncomplete: boolean | null, readersFinished: boolean | null, reason: string | null, };
export type ActivationFinalizationPhase = "not_started" | "finalizing" | "unconfirmed" | "confirmed" | "no_original_custody";
export type ActivationFinalizationDurablePhase = "release_pending" | "indeterminate" | "confirmed";
export type ActivationFinalizationRequest = { finalizationVersion: number, command: WorkerFinalizationCommand, };
export type ActivationFinalizationResponse = { finalizationVersion: number, commandId: string | null, result: ActivationFinalizationResult, };
export type ActivationFinalizationResult = { "kind": "active", receipt: WorkerFinalizationReceipt, } | { "kind": "indeterminate", message: string, } | { "kind": "rejected", message: string, };
export type ActivationFinalizationBinding = { lifetimeCommand: WorkerLifetimeActivationCommand, lifetimeRecordSha256: string, shutdownRecordSha256: string, installationId: string, scopeSha256: string, committedRootRevision: number, expectedLeaseRevision: number, sourceManifestSha256: string, residentRequestId: string, residentObservationSha256: string, };
export type WorkerFinalizationCommand = { schemaVersion: number, commandId: string, binding: ActivationFinalizationBinding, issuedAtMs: number, };
export type WorkerFinalizationReceipt = { schemaVersion: number, commandId: string, commandSha256: string, compatibility: WorkerRuntimeCompatibility, authority: StateBackupAuthority, releasedLease: WorkerUpdateLease, mode: WorkerFinalizationMode, releasedAtMs: number, };
export type WorkerFinalizationMode = "active";
export type ActivationFinalizationQuery = { finalizationObservationVersion: number, requestId: string, command: WorkerFinalizationCommand, };
export type ActivationFinalizationObservation = { finalizationObservationVersion: number, requestId: string | null, result: ActivationFinalizationObservationResult, };
export type ActivationFinalizationObservationResult = { "kind": "observed", receipt: WorkerFinalizationReceipt, observedAtMs: number, } | { "kind": "pending", commandId: string, message: string, } | { "kind": "unavailable", message: string, } | { "kind": "rejected", message: string, };
export type ActivationResidentQuery = { residentObservationVersion: number,
/**
 * Fresh correlation for one observation, not an idempotency/execution key.
 */
requestId: string, command: WorkerLifetimeActivationCommand, };
export type ActivationResidentObservation = { residentObservationVersion: number, requestId: string | null, result: ActivationResidentObservationResult, };
export type ActivationResidentObservationResult = { "kind": "observed", entry: WorkerLifetimeActivationReceipt, frame: ActivationResidentFrame, link: ControllerLinkObservation, observedAtMs: number, } | { "kind": "unavailable", message: string, } | { "kind": "rejected", message: string, };
export type ActivationResidentFrame = { schemaVersion: number, controllerBuild: BuildIdentity, controllerGeneration: string, sessionId: string, providerBuild: BuildIdentity, providerGeneration: string, context: RequestContext, sequence: number, projectionSha256: string, };
export type ActivationResidentPhase = "not_resident" | "observing" | "observed" | "unconfirmed";
export type ActivationResidentView = { phase: ActivationResidentPhase, lifetimeCommandId: string | null, residentProcess: SupervisorProcess | null, processAlive: boolean | null, originalCustodyHeld: boolean | null, observation: ActivationResidentObservation | null, reason: string | null, };
export type ActivationLifetimePhase = "not_started" | "entering" | "observing" | "observed" | "indeterminate" | "not_resident";
export type ActivationLifetimeDurablePhase = "issued" | "confirmed" | "indeterminate";
export type ActivationLifetimeView = { phase: ActivationLifetimePhase, attemptId: string | null, commandId: string | null, revision: number | null, durablePhase: ActivationLifetimeDurablePhase | null, savedReceipt: WorkerLifetimeActivationReceipt | null, residentProcess: SupervisorProcess | null, processAlive: boolean | null,
/**
 * Only the resident actor may assert this; a journal read leaves it unknown.
 */
originalCustodyHeld: boolean | null,
/**
 * Captured on actual normal IPC. Its timestamp is not a continuous promise.
 */
observedReceipt: WorkerLifetimeActivationReceipt | null, observedAtMs: number | null, reason: string | null, };
export type ArtifactRole = "worker" | "fixture" | "desktop" | "updater";
export type ArtifactDescriptor = { schemaVersion: number, kind: string, queryContract: number, role: ArtifactRole, build: BuildIdentity, targetOs: string, targetArch: string, };
export type RuntimeImageEvidence = { path: string, bytes: number, sha256: string, fileIdentity: string, querySupported: boolean, };
export type LoadedWorkerIdentity = { schemaVersion: number, kind: string, process: SupervisorProcess, runtimeIdentity: string, setId: string, manifestSha256: string, descriptor: ArtifactDescriptor, image: RuntimeImageEvidence, };
export type WorkerRuntimeCompatibility = { schemaVersion: number, kind: string, identity: LoadedWorkerIdentity, context: RequestContext, generation: string, workerConfigSha256: string, workerConfigSchema: number, workerJournalSchema: number, updaterJournalSchema: number, protocolVersion: number, observedAtMs: number, };
export type WorkerConfigCheckReport = { schemaVersion: number, kind: string, descriptor: ArtifactDescriptor, process: SupervisorProcess, config: RuntimeImageEvidence, workerConfigSchema: number, instanceId: string, workerJournalOpened: boolean, schedulerStarted: boolean, candidateVerified: boolean, runtimeApplied: boolean, };
export type WorkerRehearsalReport = { schemaVersion: number, kind: string, contractVersion: number, descriptor: ArtifactDescriptor, process: SupervisorProcess, directory: string, directoryIdentity: string, instanceId: string, generation: string, journalIncarnation: string, workerJournalSchema: number, updaterJournalSchema: number, workerConfigSchema: number, protocolVersion: number, freshJournal: boolean, ipcReady: boolean, serverStopped: boolean, controllerEnabled: boolean, directCommandsEnabled: boolean, productionStateOpened: boolean, candidateVerified: boolean, runtimeApplied: boolean, };
export type SourceManifest = { schemaVersion: number, sourceCommit: string, dirty: boolean, createdAt: string, includesBuiltUi: boolean, files: Array<SourceFile>, };
export type WorkerJournalActivationBinding = { updateId: string, attemptId: string, launchId: string, updaterOwnerId: string, updaterEpoch: number, activationRevision: number, activationRecordSha256: string, backupRecordSha256: string, physical: ActivationStateOwned, expectedAuthority: StateBackupAuthority, workerJournalSchema: number, updaterJournalSchema: number, workerConfigSha256: string, };
export type WorkerJournalActivationCommand = { schemaVersion: number, commandId: string, binding: WorkerJournalActivationBinding, issuedAtMs: number, deadlineAtMs: number, };
export type WorkerJournalActivationReceipt = { schemaVersion: number, commandId: string, updateId: string, attemptId: string, commandSha256: string, authority: StateBackupAuthority, committedAtMs: number, };
export type SourceFile = { path: string, bytes: number, sha256: string, };
export type SourceAction = "add" | "replace" | "remove" | "keep";
export type SourceChange = { path: string, action: SourceAction, previous: SourceFile | null, incoming: SourceFile | null, };
export type SourceBlockerCode = "local_modified" | "local_missing" | "unmanaged_file" | "path_type_conflict" | "case_conflict" | "layout_change";
export type SourceBlocker = { path: string, code: SourceBlockerCode, message: string, };
export type SourcePlan = { changes: Array<SourceChange>, blockers: Array<SourceBlocker>,
/**
 * Source preconditions only. Never authorizes filesystem writes or shutdown.
 */
canApply: boolean, };
export type UpdatePhase = "requested" | "preparing" | "source_applying" | "building" | "validating_candidate" | "candidate_verified" | "draining" | "quiesced" | "stopping" | "replacing" | "verifying_local" | "awaiting_controller" | "aborting" | "committed" | "deferred" | "failed_before_cutover" | "manual_intervention";
export type DesktopUpdateState = "in_progress" | "awaiting_worker_confirmation" | "activation_unknown" | "worker_confirmed" | "deferred" | "failed_before_cutover" | "manual_intervention";
export type DesktopUpdateStatus = { schemaVersion: number, updateId: string, rootRevision: number, finalizationRevision: number | null, phase: UpdatePhase, state: DesktopUpdateState, targetSourceCommit: string, updatedAtMs: number, };
export type DesktopEarlyUpdateAttempt = { schemaVersion: number, attemptId: string, key: string, targetSourceCommit: string, detail: string, reportedAtMs: number, update?: DesktopUpdateStatus,
/**
 * Display this warning only while the underlying journal presentation
 * is the one that preceded it. Clock adjustments do not change ordering.
 */
previousOutcome: DesktopUpdateStatus | null, };
export type UpdateEvent = { "kind": "runtime_baseline_admitted" } | { "kind": "runtime_baseline_verified" } | { "kind": "runtime_preimages_admitted" } | { "kind": "runtime_preimages_verified" } | { "kind": "begin_preparation" } | { "kind": "begin_source_apply" } | { "kind": "source_verified" } | { "kind": "build_succeeded" } | { "kind": "candidate_health_admitted" } | { "kind": "candidate_accepted" } | { "kind": "begin_drain" } | { "kind": "quiesce", "data": { dispatchClosed: boolean, acceptedOperations: number, physicalOwners: number, uncertainOwners: number, } } | { "kind": "begin_shutdown" } | { "kind": "shutdown_verified" } | { "kind": "files_verified" } | { "kind": "local_health_verified" } | { "kind": "controller_confirmed" } | { "kind": "begin_abort" } | { "kind": "abort_completed" } | { "kind": "defer" } | { "kind": "fail" };
export type UpdateSourcePin = {
/**
 * Filename only. The installed policy chooses the source delivery directory.
 */
archiveName: string, archiveSha256: string, manifestSha256: string, sourceCommit: string, };
export type UpdateInstallationPin = { installationId: string, scopeSha256: string, workerBuildId: string, workerConfigSha256: string,
/**
 * Existing SOURCE snapshot manifest. The installed runtime manifest is a
 * separate pin, recorded by RuntimeBaseline; their hashes normally differ.
 */
baselineManifestSha256: string, };
export type UpdateRequest = { contractVersion: number, idempotencyKey: string, source: UpdateSourcePin, expected: UpdateInstallationPin, };
export type UpdateRecord = { updateId: string, revision: number, phase: UpdatePhase, request: UpdateRequest, acceptedAtMs: number, updatedAtMs: number, reason: string | null, };
export type UpdateDesktopMode = "headless" | "save_and_exit";
export type ManagedUpdate = { request: UpdateRequest, desktop: UpdateDesktopMode, reason: string, };
export type ManagedUpdatePhase = "admitting" | "building_fresh_updater" | "starting_supervisor" | "preparing_candidate" | "preparing_desktop" | "continuing" | "indeterminate" | "historical" | "aborted";
export type ManagedUpdateView = { key: string, phase: ManagedUpdatePhase, update: UpdateRecord | null, coordinator: CoordinatorStatus | null, elapsedMs: number, error: string | null, };
export type CoordinatorPhase = "historical" | "running" | "prepared" | "indeterminate" | "completed";
export type CoordinatorStatus = { phase: CoordinatorPhase, stage: string | null, error: string | null, };
export type AgentUpdateCommand = { "kind": "inspect" } | { "kind": "start", update: ManagedUpdate, } | { "kind": "observe", key: string, };
export type AgentUpdateRequest = { managementVersion: number, context: RequestContext,
/**
 * Copied from the observed worker, never silently rebound on Start retry.
 */
expectedWorkerGeneration: string, command: AgentUpdateCommand, };
export type AgentUpdateOutcome = "responded" | "rejected_before_dispatch" | "unconfirmed";
export type AgentUpdateReply = { managementVersion: number, outcome: AgentUpdateOutcome, context: RequestContext | null,
/**
 * Actual serving generation; historical observation may survive cutover.
 */
workerGeneration: string | null, installation: UpdateInstallationPin | null, operation: ManagedUpdateView | null, error: string | null, };
export type UpdateCommand = { idempotencyKey: string, expectedRevision: number, event: UpdateEvent, reason: string, };
export type UpdateTransition = {
/**
 * Installation-wide order; a revision is scoped to one update.
 */
sequence: number, updateId: string, revision: number, previousPhase: UpdatePhase | null, phase: UpdatePhase, occurredAtMs: number, ownerEpoch: number, ownerId: string, command: UpdateCommand | null, };
export type WorkerUpdateSpec = { updateId: string, instanceId: string, journalIncarnation: string, workerGeneration: string, updaterOwnerId: string, updaterEpoch: number, sourceDirectory: string, baselineManifestSha256: string, targetManifestSha256: string,
/**
 * Derived by worker from registered workspace overlap, never caller assertions.
 */
projects: Array<string>, };
export type WorkerUpdatePhase = "source_pending" | "source_held" | "draining" | "quiescing" | "quiesced" | "released";
export type WorkerUpdateLease = { spec: WorkerUpdateSpec, revision: number, phase: WorkerUpdatePhase, acceptedAtMs: number, updatedAtMs: number, reason: string, };
export type WorkerUpdateAction = "acquire_source" | "begin_drain" | "close_dispatch" | "confirm_quiesced" | "release";
export type WorkerUpdateCommand = { commandId: string, expectedRevision: number, action: WorkerUpdateAction, sourceManifestSha256: string | null, reason: string, };
export type WorkerUpdateBlockers = { acceptedOperations: number, logicalOwners: number, inFlightEffects: number, physicalOwners: number, uncertainOwners: number, };
export type WorkerDrainObservation = { schemaVersion: number, context: RequestContext, workerGeneration: string, lease: WorkerUpdateLease | null, acceptedOperations: number, logicalOwners: number, inFlightEffects: number, queueRevision: string, queueMode: QueueMode, observedAtMs: number, };
export type UpdateBuildSpec = { attemptId: string, updateId: string, requestKey: string, platform: string, ownerId: string, ownerEpoch: number, workerSourceSpec: WorkerUpdateSpec, workerLeaseRevision: number, sourceDirectory: string, runtimeDirectory: string, sourceManifestSha256: string, command: ResolvedCommand, jobName: string | null, sourceAvailableBytesBefore: number, runtimeAvailableBytesBefore: number, acceptedAtMs: number, };
export type UpdateBuildPhase = "intent" | "spawned" | "resume_granted" | "running" | "completed" | "indeterminate";
export type UpdateBuildOutcome = "succeeded" | "failed" | "timed_out" | "spawn_failed";
export type UpdateBuildOutput = { retainedBytes: number, observedBytes: number, sha256: string, error: string | null, };
export type UpdateCompilerOutputRequest = { attemptId: string, stream: OutputStream, offset: number, limitBytes: number, fileIdentity: string | null, };
export type UpdateCompilerOutputPage = { schemaVersion: number, kind: string, readOnly: boolean, updateId: string, attemptId: string, buildRevision: number, observedAtMs: number, phase: UpdateBuildPhase, stream: OutputStream, offset: number, nextOffset: number, availableBytes: number, fileIdentity: string | null, bytes: Array<number>, hasMore: boolean, captureComplete: boolean, proofVerified: boolean, observedBytes: number | null, quotaTruncated: boolean | null, outputError: string | null, };
export type UpdateBuildRecord = { schemaVersion: number, spec: UpdateBuildSpec, revision: number, phase: UpdateBuildPhase, process: SupervisorProcess | null, outcome: UpdateBuildOutcome | null, exitCode: number | null, cleanupVerified: boolean, stdout: UpdateBuildOutput | null, stderr: UpdateBuildOutput | null, updatedAtMs: number, reason: string, };
export type SupervisorProcess = { processId: number, birth: string, hostId: string, sessionId: number, };
export type ActivationLifetimeQuery = { lifetimeObservationVersion: number, command: WorkerLifetimeActivationCommand, };
export type ActivationLifetimeObservation = { lifetimeObservationVersion: number, result: ActivationLifetimeObservationResult, };
export type ActivationLifetimeObservationResult = { "kind": "observed", receipt: WorkerLifetimeActivationReceipt, observedAtMs: number, } | { "kind": "rejected", message: string, };
export type SupervisorPhase = "intent" | "spawned" | "ready" | "active" | "keeper" | "stopped" | "indeterminate";
export type SupervisorSpec = { launchId: string, updateId: string, parent: SupervisorProcess, parentOwnerId: string, parentEpoch: number, tokenSha256: string, configPath: string, configSha256: string, runtimeDirectory: string, imagePath: string, imageSha256: string, imageIdentity: string, excludedDomain: string | null, endpoint: string, acceptedAtMs: number,
/**
 * Absent in legacy records: their original bootstrap window remains10s.
 */
startupDeadlineAtMs?: number | null, worker?: SupervisorWorkerBinding | null, };
export type SupervisorRecord = { schemaVersion: number, spec: SupervisorSpec, phase: SupervisorPhase, revision: number, process: SupervisorProcess | null, ownerId: string | null, ownerEpoch: number | null, updatedAtMs: number, reason: string, };
export type SupervisorAction = "observe" | "handoff" | "stop" | "worker_control" | "prepare_source" | "observe_preparation" | "build_candidate" | "abort_before_cutover" | "verify_candidate_artifacts" | "observe_worker_runtime" | "capture_runtime_baseline" | "observe_runtime_baseline" | "archive_runtime_preimages" | "observe_runtime_preimages" | "observe_worker_compatibility" | "validate_candidate_health" | "observe_candidate_health" | "observe_worker_receipt" | "observe_worker_drain" | "drain_candidate" | "observe_candidate_drain" | "shutdown_candidate" | "observe_candidate_shutdown" | "shutdown_candidate_for_backup" | "backup_worker_state" | "observe_state_backup" | "prepare_runtime_files" | "observe_runtime_files" | "replace_runtime" | "observe_runtime_replacement" | "capture_candidate_support" | "observe_candidate_support" | "drain_compatible_candidate" | "observe_compatible_drain" | "prepare_activation" | "observe_activation_preparation" | "bind_activation_files" | "observe_activation_files" | "launch_activation_receiver" | "observe_activation_process" | "handoff_activation_state" | "observe_activation_state" | "activate_journal_writer" | "observe_journal_writer" | "activate_local_service" | "observe_local_service" | "connect_activation_controller" | "observe_activation_controller" | "enter_activation_lifetime" | "observe_activation_lifetime" | "observe_resident_connection" | "finalize_activation" | "observe_activation_finalization";
export type SupervisorRequest = { contractVersion: number, launchId: string, expectedRevision: number, action: SupervisorAction, token: string, workerCommand?: WorkerUpdateControlCommand | null, };
export type SupervisorResponse = { contractVersion: number, launchId: string, record: SupervisorRecord | null, error: string | null, workerControl?: WorkerUpdateControlResponse | null, preparation?: UpdatePreparationView | null, };
export type UpdatePreparationView = { schemaVersion: number, observedAtMs: number, update: UpdateRecord, source: SourceTransactionRecord | null, sourceAppliedFiles: number, build: UpdateBuildRecord | null,
/**
 * Observation of this supervisor's blocking driver, separate from saved state.
 */
driverActive: boolean, driverError: string | null,
/**
 * V7+ replies include this projection; v1-v6 keep their JSON shape.
 */
runtimeBaseline?: RuntimeBaselineView | null,
/**
 * V8/view schema 3 only; older contracts omit the field entirely.
 */
runtimePreimages?: RuntimePreimagesView | null,
/**
 * V10/view schema 4; older contracts omit it entirely.
 */
candidateHealth?: CandidateHealthView | null,
/**
 * V13/view schema 5 only; older replies omit this field.
 */
candidateDrain?: CandidateDrainView | null,
/**
 * V14/view schema6; older contracts omit it entirely.
 */
candidateShutdown?: CandidateShutdownView | null,
/**
 * V15/view7 only; old views omit this field. Historical data is not custody.
 */
candidateStateBackup?: CandidateStateBackupView | null,
/**
 * V16/view8 only; older replies omit this saved-data projection.
 */
runtimePreparation?: RuntimePreparationView | null,
/**
 * V17/view9 only. Physical custody is always a live observation, never data authority.
 */
runtimeReplacement?: RuntimeReplacementView | null,
/**
 * V18/view10 only. A checked report is passive evidence, never a drain permit.
 */
candidateSupport?: CandidateSupportView | null,
/**
 * V19/view11 only. A blocked decision never emits BeginDrain.
 */
compatibleDrain?: CompatibleDrainView | null,
/**
 * V20/view12 only. No nonce or execution permission is exposed.
 */
activationPreparation?: ActivationPreparationView | null, activationFiles?: ActivationFilesView | null,
/**
 * Internal22/view14. Saved receipts and live resources are separate.
 */
activationProcess?: ActivationProcessView | null,
/**
 * Internal23/view15 only. Old views omit this field.
 */
activationState?: ActivationStateView | null,
/**
 * Internal24/view16 only. Saved commit and current resident owner differ.
 */
activationWriter?: ActivationWriterView | null,
/**
 * Internal25/view17. Historical confirmations alone imply no live service.
 */
activationService?: ActivationServiceView | null,
/**
 * Internal26/view18 only. Historical connection evidence grants no startup.
 */
activationController?: ActivationControllerView | null,
/**
 * Internal27/view19 only. Saved entry and current observation are separate.
 */
activationLifetime?: ActivationLifetimeView | null,
/**
 * Internal28/view20 only. Old replies omit this volatile observation.
 */
activationResident?: ActivationResidentView | null,
/**
 * Internal29/view21 only. Saved success and physical custody stay separate.
 */
activationFinalization?: ActivationFinalizationView | null, };
export type RuntimePreparationPhase = "not_admitted" | "admitting" | "admitted" | "creating_directory" | "preparing_files" | "prepared" | "indeterminate" | "blocked";
export type RuntimePreparationView = { phase: RuntimePreparationPhase, attemptId: string | null, revision: number | null, directory: string | null, preparedFiles: number, totalFiles: number, issuedFile: string | null, totalBytes: number | null, reason: string | null, };
export type RuntimeReplacementPhase = "not_admitted" | "admitting" | "acquiring" | "creating_directory" | "moving_files" | "files_moved" | "indeterminate" | "blocked";
export type RuntimeReplacementMove = "retire" | "place";
export type RuntimeReplacementView = { phase: RuntimeReplacementPhase, attemptId: string | null, revision: number | null, directory: string | null, retiredFiles: number, installedFiles: number, totalFiles: number, issuedFile: string | null, issuedMove: RuntimeReplacementMove | null, physicalCustodyHeld: boolean, reason: string | null, };
export type UpdaterBuildFlavor = "standard" | "validation";
export type UpdaterRuntimeSupport = { schemaVersion: number, kind: string, queryContract: number, descriptor: ArtifactDescriptor, process: SupervisorProcess, updaterJournalSchema: number, buildFlavor: UpdaterBuildFlavor, finalStateBackupContract: number | null, runtimePreparationContract: number | null, runtimeReplacementContract: number | null, activationContract: number | null, controllerConfirmationContract: number | null, desktopUpdateContract: number | null, };
export type UpdaterExecutionContract = "final_state_backup" | "runtime_preparation" | "runtime_replacement" | "activation" | "controller_confirmation" | "desktop_update";
export type UpdaterCompatibilityPolicy = "same_schema_install_v1";
export type UpdaterDriverContracts = { schemaVersion: number, buildFlavor: UpdaterBuildFlavor, finalStateBackup: number | null, runtimePreparation: number | null, runtimeReplacement: number | null, activation: number | null, controllerConfirmation: number | null, desktopUpdate: number | null, };
export type UpdaterCompatibilityBlocker = { "kind": "unsupported_query", } | { "kind": "invalid_driver_context", } | { "kind": "invalid_descriptor", } | { "kind": "uncommitted_build", } | { "kind": "validation_build", } | { "kind": "validation_executor", } | { "kind": "journal_schema_mismatch", expected: number, actual: number, } | { "kind": "missing_contract", contract: UpdaterExecutionContract, } | { "kind": "contract_version_mismatch", contract: UpdaterExecutionContract, expected: number, actual: number, } | { "kind": "driver_not_implemented", contract: UpdaterExecutionContract, };
export type UpdaterCompatibilityAssessment = { schemaVersion: number,
/**
 * Frozen meaning: full same-schema set, including desktop coordination.
 */
policy: UpdaterCompatibilityPolicy, expectedUpdaterJournalSchema: number, blockers: Array<UpdaterCompatibilityBlocker>, };
export type RuntimeBaselineView = { "phase": "not_admitted" } | { "phase": "pending", intentRevision: number, admittedAtMs: number, } | { "phase": "verified", intentRevision: number, receiptRevision: number, observedAtMs: number, setId: string, workerProcess: SupervisorProcess, workerImageSha256: string, };
export type RuntimePreimagesView = { "phase": "not_admitted" } | { "phase": "pending", intentRevision: number, admittedAtMs: number, directory: string, } | { "phase": "verified", intentRevision: number, receiptRevision: number, completedAtMs: number, directory: string, fileCount: number, totalBytes: number, };
export type CandidateHealthPhase = "not_admitted" | "pending" | "verified" | "rejected" | "cancelled" | "indeterminate";
export type CandidateHealthView = { phase: CandidateHealthPhase, revision: number | null, attemptId: string | null, configProcess: SupervisorProcess | null, rehearsalProcess: SupervisorProcess | null, cleanupVerified: boolean, reason: string | null, };
export type CandidateSupportViewPhase = "not_admitted" | "admitting" | "admitted" | "creating" | "resume_granted" | "running" | "captured" | "checked" | "unsupported" | "rejected" | "cancelled" | "indeterminate";
export type CandidateSupportView = { phase: CandidateSupportViewPhase, revision: number | null, attemptId: string | null, command: ResolvedCommand | null, process: SupervisorProcess | null, report: UpdaterRuntimeSupport | null, assessment: UpdaterCompatibilityAssessment | null,
/**
 * Saved cleanup evidence; not an observation of current physical custody.
 */
cleanupVerified: boolean, reason: string | null, };
export type CompatibleDrainPhase = "not_admitted" | "admitting" | "blocked" | "draining" | "quiesced" | "indeterminate" | "aborted";
export type CompatibleDrainView = { phase: CompatibleDrainPhase, attemptId: string | null, supportAttemptId: string | null, supportRevision: number | null, drainAttemptId: string | null, decidedAtMs: number | null, assessment: UpdaterCompatibilityAssessment | null, reason: string | null, };
export type ActivationPreparationPhase = "not_prepared" | "preparing" | "prepared" | "progressed" | "indeterminate" | "blocked";
export type ActivationPreparationView = { phase: ActivationPreparationPhase, attemptId: string | null, revision: number | null, setId: string | null, replacementSha256: string | null, worker: RuntimeImageEvidence | null, workerConfigSha256: string | null, preparedAtMs: number | null,
/**
 * Live owner observation only; never deserialized into execution authority.
 */
physicalCustodyHeld: boolean, reason: string | null, };
export type ActivationFilesPhase = "not_bound" | "binding" | "bound" | "indeterminate";
export type ActivationFilesView = { phase: ActivationFilesPhase, attemptId: string | null, setId: string | null, heldFiles: number, worker: RuntimeImageEvidence | null, manifestSha256: string | null, originalStateHeld: boolean, reason: string | null, };
export type ActivationProcessPhase = "not_started" | "launching" | "ready_for_state" | "indeterminate" | "not_resident";
export type ActivationDurablePhase = "prepared" | "creating" | "created" | "resume_granted" | "ready_for_state" | "handoff_issued" | "state_owned" | "local_verified" | "creation_failed" | "indeterminate";
export type ActivationProcessView = { phase: ActivationProcessPhase, attemptId: string | null, revision: number | null, durablePhase: ActivationDurablePhase | null, savedProcess: SupervisorProcess | null, jobName: string | null, savedReady: LoadedWorkerIdentity | null,
/**
 * Actual retained child identity, never reconstructed from saved_process.
 */
residentProcess: SupervisorProcess | null,
/**
 * None while a blocking owner is not observed; false on a cold reader.
 */
processCustodyHeld: boolean | null, processAlive: boolean | null, originalStateHeld: boolean, stdoutTail: string | null, stderrTail: string | null, outputIncomplete: boolean | null, captureComplete: boolean | null, reason: string | null, };
export type ActivationStateOwned = { attemptId: string, process: SupervisorProcess, context: RequestContext, generation: string, state: WorkerShutdownState, observedAtMs: number, };
export type ActivationStatePhase = "not_started" | "handing_off" | "state_owned" | "indeterminate" | "not_resident";
export type ActivationStateView = { phase: ActivationStatePhase, attemptId: string | null, revision: number | null, durablePhase: ActivationDurablePhase | null, savedOwnership: ActivationStateOwned | null,
/**
 * Resident original custody, not an assertion that an arbitrary lock is
 * free. None while the sole blocking owner cannot be observed; false cold.
 */
originalLockHeld: boolean | null, residentProcess: SupervisorProcess | null, processAlive: boolean | null, reason: string | null, };
export type ActivationWriterPhase = "not_started" | "activating" | "confirmed" | "indeterminate" | "not_resident";
export type ActivationWriterDurablePhase = "issued" | "confirmed" | "indeterminate";
export type ActivationWriterView = { phase: ActivationWriterPhase, attemptId: string | null,
/**
 * Resident dispatch key may precede durable Issued; not an admission grant.
 */
commandId: string | null, revision: number | null, durablePhase: ActivationWriterDurablePhase | null, savedReceipt: WorkerJournalActivationReceipt | null, residentProcess: SupervisorProcess | null, processAlive: boolean | null, reason: string | null, };
export type ActivationServicePhase = "not_started" | "activating" | "confirmed" | "indeterminate" | "not_resident";
export type ActivationControllerPhase = "not_started" | "connecting" | "observed" | "indeterminate" | "not_resident";
export type ActivationControllerDurablePhase = "issued" | "confirmed" | "indeterminate";
export type ActivationControllerView = { phase: ActivationControllerPhase, attemptId: string | null, commandId: string | null, revision: number | null, durablePhase: ActivationControllerDurablePhase | null, savedReceipt: WorkerControllerActivationReceipt | null, residentProcess: SupervisorProcess | null, processAlive: boolean | null,
/**
 * Captured independently on normal IPC by the original parent. These are
 * evidence of that observation, not a continuously current connection.
 */
observedProjection: ControllerReadinessProjection | null, observedLink: ControllerLinkObservation | null, reason: string | null, };
export type ActivationServiceDurablePhase = "issued" | "confirmed" | "indeterminate";
export type ActivationServiceView = { phase: ActivationServicePhase, attemptId: string | null, commandId: string | null, revision: number | null, durablePhase: ActivationServiceDurablePhase | null, savedReceipt: WorkerServiceActivationReceipt | null, residentProcess: SupervisorProcess | null, processAlive: boolean | null, reason: string | null, };
export type WorkerServiceActivationBinding = { writerCommand: WorkerJournalActivationCommand, writerReceipt: WorkerJournalActivationReceipt, writerRecordSha256: string, expectedWorker: LoadedWorkerIdentity, workerConfigSchema: number, protocolVersion: number, };
export type WorkerServiceActivationCommand = { schemaVersion: number, commandId: string, binding: WorkerServiceActivationBinding, issuedAtMs: number, deadlineAtMs: number, };
export type WorkerServiceActivationReceipt = { schemaVersion: number, commandId: string, updateId: string, attemptId: string, commandSha256: string, authority: StateBackupAuthority, compatibility: WorkerRuntimeCompatibility, };
export type WorkerControllerActivationEndpoint = { id: string, url: string, };
export type WorkerControllerActivationTopology = { schemaVersion: number, primary: string, confirmationEndpointId: string, controllers: Array<WorkerControllerActivationEndpoint>, };
export type WorkerControllerActivationBinding = { serviceCommand: WorkerServiceActivationCommand, serviceReceipt: WorkerServiceActivationReceipt, serviceRecordSha256: string, localRecordSha256: string, topology: WorkerControllerActivationTopology, };
export type WorkerControllerActivationCommand = { schemaVersion: number, commandId: string, binding: WorkerControllerActivationBinding, issuedAtMs: number, deadlineAtMs: number, };
export type WorkerControllerSessionEvidence = { controllerId: string, controllerUrl: string, controllerNodeId: string, controllerGeneration: string, sessionId: string, controllerBuild: BuildIdentity, workerContext: RequestContext, workerGeneration: string, workerBuild: BuildIdentity, connectionAttempt: number, projectionSequence: number, projectionSha256: string, connectedAtMs: number, };
export type WorkerControllerActivationReceipt = { schemaVersion: number, commandId: string, updateId: string, attemptId: string, commandSha256: string, authority: StateBackupAuthority, compatibility: WorkerRuntimeCompatibility, session: WorkerControllerSessionEvidence, };
export type WorkerLifetimeActivationMode = "supervised_quarantine";
export type WorkerLifetimeActivationBinding = { updateId: string, attemptId: string, launchId: string, updaterOwnerId: string, updaterEpoch: number, rootRevision: number, controllerCommandId: string, controllerRecordSha256: string, localRecordSha256: string, keeper: SupervisorProcess, jobName: string, compatibility: WorkerRuntimeCompatibility, authority: StateBackupAuthority, };
export type WorkerLifetimeActivationCommand = { schemaVersion: number, commandId: string, binding: WorkerLifetimeActivationBinding, mode: WorkerLifetimeActivationMode, issuedAtMs: number, deadlineAtMs: number, };
export type WorkerLifetimeActivationReceipt = { schemaVersion: number, commandId: string, updateId: string, attemptId: string, commandSha256: string, keeper: SupervisorProcess, jobName: string, compatibility: WorkerRuntimeCompatibility, authority: StateBackupAuthority, mode: WorkerLifetimeActivationMode, };
export type CandidateDrainPhase = "not_admitted" | "starting" | "waiting_accepted" | "closing_dispatch" | "confirming_quiescence" | "quiesced" | "indeterminate" | "aborted";
export type CandidateDrainView = { phase: CandidateDrainPhase, attemptId: string | null, confirmedCommands: number, quiescedRevision: number | null,
/**
 * Optional live sample from a separate worker snapshot, never atomic with
 * updater evidence. Absent after supervisor restart; not an approval.
 */
workerObservation: WorkerDrainObservation | null, };
export type WorkerShutdownCommand = { commandId: string, expectedLeaseRevision: number, intentSha256: string, reason: string, };
export type WorkerShutdownState = { stateDirectory: string, directoryIdentity: string, journalIdentity: string, lockIdentity: string, };
export type WorkerShutdownReceipt = { schemaVersion: number, updateId: string, launchId: string, updaterOwnerId: string, updaterEpoch: number, command: WorkerShutdownCommand, lease: WorkerUpdateLease, process: SupervisorProcess, state: WorkerShutdownState, acceptedAtMs: number, };
export type WorkerShutdownInspectionReport = { schemaVersion: number, kind: string, requestSha256: string, descriptor: ArtifactDescriptor, helperProcess: SupervisorProcess, helperImage: RuntimeImageEvidence, workerConfig: RuntimeImageEvidence, state: WorkerShutdownState, receipt: WorkerShutdownReceipt | null, workerJournalSchema: number, journalOpenedReadOnly: boolean, workerConstructed: boolean, schedulerStarted: boolean, recoveryMarkerChanged: boolean, runtimeApplied: boolean, };
export type CandidateShutdownPhase = "not_admitted" | "preparing" | "prepared" | "awaiting_acceptance" | "awaiting_exit_and_lock" | "exited" | "indeterminate" | "blocked";
export type CandidateShutdownView = { phase: CandidateShutdownPhase, attemptId: string | null, commandId: string | null, deliveryRevision: number | null, acceptedAtMs: number | null, exitedAtMs: number | null,
/**
 * A live supervisor retains the opaque guard. Historical exit data alone
 * cannot restore it; this boolean is not execution authority.
 */
physicalCustodyHeld: boolean, };
export type CandidateStateBackupPhase = "not_admitted" | "preparing" | "prepared" | "starting_helper" | "copying_state" | "verifying_backup" | "verified" | "indeterminate" | "blocked";
export type CandidateStateBackupView = { phase: CandidateStateBackupPhase, attemptId: string | null, revision: number | null, helperProcess: SupervisorProcess | null, completedAtMs: number | null, backupBytes: number | null, backupSha256: string | null, reason: string | null, };
export type StateBackupAuthority = { incarnation: string, epoch: number,
/**
 * Fingerprint of the complete private authority header; no execution token.
 */
fingerprintSha256: string, };
export type StateBackupFileEvidence = { path: string, bytes: number, sha256: string, fileIdentity: string, };
export type WorkerStateBackupReport = { schemaVersion: number, kind: string, inputSha256: string, updateId: string, attemptId: string, helperDescriptor: ArtifactDescriptor, helperProcess: SupervisorProcess, helperImage: RuntimeImageEvidence, workerConfig: RuntimeImageEvidence, state: WorkerShutdownState, workerJournalSchema: number, sourceAuthority: StateBackupAuthority, backupAuthority: StateBackupAuthority, shutdownReceipt: WorkerShutdownReceipt, backup: StateBackupFileEvidence, pageSize: number, pageCount: number, completedAtMs: number, integrityVerified: boolean, backupCreatedNew: boolean, journalOpenedReadOnly: boolean, workerConstructed: boolean, schedulerStarted: boolean, recoveryMarkerChanged: boolean, runtimeApplied: boolean, };
export type SupervisorWorkerBinding = { context: RequestContext, generation: string, build: BuildIdentity, process: SupervisorProcess, configSha256: string, endpoint: string, };
export type WorkerUpdateControlCommand = { "action": "observe" } | { "action": "observe_runtime" } | { "action": "observe_compatibility" } | { "action": "observe_receipt", command: WorkerUpdateCommand, } | { "action": "observe_drain" } | { "action": "observe_shutdown_state" } | { "action": "request_shutdown", command: WorkerShutdownCommand, } | { "action": "observe_shutdown_receipt", command: WorkerShutdownCommand, } | { "action": "begin_source" } | { "action": "advance", command: WorkerUpdateCommand, };
export type WorkerUpdateControlRequest = { controlVersion: number, binding: SupervisorWorkerBinding, updateId: string, launchId: string, supervisor: SupervisorProcess, updaterOwnerId: string, updaterEpoch: number, command: WorkerUpdateControlCommand, };
export type WorkerUpdateControlResponse = { controlVersion: number, binding: SupervisorWorkerBinding, updateId: string, launchId: string, result: WorkerUpdateControlResult, };
export type WorkerUpdateControlResult = { "kind": "snapshot", lease: WorkerUpdateLease | null, } | { "kind": "runtime_identity", identity: LoadedWorkerIdentity, } | { "kind": "runtime_compatibility", compatibility: WorkerRuntimeCompatibility, } | { "kind": "command_receipt", command: WorkerUpdateCommand, receipt: WorkerUpdateLease | null, observedAtMs: number, } | { "kind": "drain_observation", observation: WorkerDrainObservation, } | { "kind": "shutdown_state", state: WorkerShutdownState, } | { "kind": "shutdown_receipt", command: WorkerShutdownCommand, receipt: WorkerShutdownReceipt | null, observedAtMs: number, } | { "kind": "error", message: string, };
export type SourceTransactionPhase = "prepared" | "applying" | "verified" | "blocked" | "aborted";
export type SourceFileState = "planned" | "intent" | "applied";
export type SourceTransactionRecord = { schemaVersion: number, updateId: string, sourceDirectory: string, runtimeDirectory: string, stageDirectory: string, transactionDirectory: string, sourceDirectoryIdentity: string, stageDirectoryIdentity: string, transactionDirectoryIdentity: string, workerSourceSpec: WorkerUpdateSpec, workerLeaseRevision: number, planSha256: string, totalFiles: number, revision: number, phase: SourceTransactionPhase, acceptedAtMs: number, updatedAtMs: number, reason: string | null, };
export type SourceFileObservation = { ordinal: number, change: SourceChange, state: SourceFileState, };
export type SourceTransactionStatus = { schemaVersion: number, kind: string, readOnly: boolean, transaction: SourceTransactionRecord, appliedFiles: number, files: Array<SourceFileObservation>, hasMore: boolean, observedAtMs: number, };
export type OperationRef = { context: RequestContext, kind: HistoryKind, operationId: string, };
export type AdmissionWatermarks = { tasks: string, imports: string, workflows: string, applications: string, };
export type OperationCursor = { context: RequestContext, querySha256: string, watermarks: AdmissionWatermarks, before: HistoryCursor, };
export type OperationQuery = { projectId: string | null, kind: HistoryKind | null, search: string, limit: number, cursor: OperationCursor | null, };
export type OperationPageRequest = { context: RequestContext, query: OperationQuery, };
export type OperationResource = { leaseId: string, owner: OperationRef, state: ObservedLeaseState, scope: ObservedLeaseScope, revision: string, reason: string | null, };
export type OperationObservation = { reference: OperationRef, projectId: string, state: OperationState, revision: string, label: string, reason: string | null, textTruncated: boolean, acceptedAtMs: number, finishedAtMs: number | null, lastEventSequence: string | null, related: Array<OperationRef>, resources: Array<OperationResource>, resourcesTruncated: boolean, };
export type OperationPage = { schemaVersion: number, context: RequestContext, observationId: string, observedAtMs: number, records: Array<OperationObservation>, nextCursor: OperationCursor | null, hasMore: boolean, readOnly: boolean, };
export type ControllerConnectionsQuery = Record<symbol, never>;
export type ControllerConnectionsRequest = { context: RequestContext, };
export type NetworkRpcObservation = { inFlight: number, limit: number, admitted: string, completed: string, rejected: string, };
export type ControllerLinkObservation = { id: string, connection: ControllerConnection, attempts: string, lastConnectedAtMs: number | null, lastDisconnectedAtMs: number | null, lastError: string | null, rpc: NetworkRpcObservation, };
export type ControllerConnections = { schemaVersion: number, context: RequestContext, provider: BuildIdentity, workerGeneration: string, observedAtMs: number, primary: string | null, connections: Array<ControllerLinkObservation>, rpc: NetworkRpcObservation, };
export type OperationCreator = { "kind": "local", workerGeneration: string, } | { "kind": "controller", workerGeneration: string, controllerId: string, controllerNodeId: string, controllerGeneration: string, sessionId: string, };
export type OperationAttributionQuery = { kind: HistoryKind, operationId: string, };
export type OperationAttributionRequest = { context: RequestContext, query: OperationAttributionQuery, };
export type OperationAttribution = { schemaVersion: number, reference: OperationRef, creator: OperationCreator | null, inheritedFrom: OperationRef | null, provider: BuildIdentity, workerGeneration: string, observedAtMs: number, };
export type CancellationIntent = { requestedAtMs: number, actor: OperationCreator | null, inheritedFrom: OperationRef | null, };
export type OperationCancellation = { schemaVersion: number, reference: OperationRef, intent: CancellationIntent | null, provider: BuildIdentity, workerGeneration: string, observedAtMs: number, };
export type WorkSchedulingPolicy = { maxConcurrentWork: number, };
export type WorkSchedulingObservation = { schemaVersion: number, provider: BuildIdentity, context: RequestContext, maxConcurrentWork: number | null, occupiedSlots: number, uncertainSlots: number, queuedOperations: number, observedAtMs: number, readOnly: boolean, };
export type QueuePolicy = { maxPendingRoots: number, maxPendingRootsPerProject: number | null, };
export type QueueProjectPending = { projectId: string, pendingRoots: number, };
export type QueueControlObservation = { schemaVersion: number, provider: BuildIdentity, context: RequestContext, revision: string, mode: QueueMode, policy: QueuePolicy | null, pendingRoots: number, projects: Array<QueueProjectPending>, blockers: Array<QueueBlocker>, lastCommandId: string | null, changedAtMs: number, observedAtMs: number, readOnly: boolean, };
export type QueueMode = "running" | "admission_paused" | "dispatch_paused" | "paused";
export type QueueBlocker = { "code": "admission_paused" } | { "code": "dispatch_paused" } | { "code": "global_limit", limit: number, } | { "code": "project_limit", projectId: string, limit: number, };
export type QueueControlCommand = { "kind": "observe", commandId: string | null, } | { "kind": "set", commandId: string, expectedRevision: string, mode: QueueMode, };
export type QueueControlRequest = { queueControlVersion: number, context: RequestContext, command: QueueControlCommand, };
export type QueueControlReceipt = { context: RequestContext, commandId: string, fromRevision: string, toRevision: string, mode: QueueMode, changed: boolean, changedAtMs: number, };
export type QueueControlResponse = { queueControlVersion: number, context: RequestContext | null, result: QueueControlResult, };
export type QueueControlResult = { "kind": "observed", observation: QueueControlObservation, receipt: QueueControlReceipt | null, } | { "kind": "applied", observation: QueueControlObservation, receipt: QueueControlReceipt, } | { "kind": "rejected", code: QueueControlError, message: string, } | { "kind": "unconfirmed", message: string, };
export type QueueControlError = "unsupported_version" | "invalid_request" | "scope_mismatch" | "read_only" | "revision_conflict" | "key_conflict" | "unavailable";
export type ResourceKind = "build" | "cache" | "binary" | "ipc" | "port" | "interactive";
export type ResourceDefinition = { id: string, kind: ResourceKind, capacity: number, };
export type ResourceRequirement = { resourceId: string, units: number, };
export type ProjectResourceBindings = { projectId: string, task: Array<ResourceRequirement>, import: Array<ResourceRequirement>, build: Array<ResourceRequirement>, start: Array<ResourceRequirement>, };
export type ResourceSchedulingPolicy = { resources: Array<ResourceDefinition>, projects: Array<ProjectResourceBindings>, };
export type ResourceCapacityObservation = { id: string, kind: ResourceKind, capacity: number | null, usedUnits: number, uncertainUnits: number, };
export type ResourceOwnerObservation = { resourceId: string, leaseId: string, projectId: string, operationKind: HistoryKind, operationId: string, units: number, state: ObservedLeaseState, applicationLifetime: boolean, };
export type ResourceSchedulingObservation = { schemaVersion: number, provider: BuildIdentity, context: RequestContext, policyGeneration: string, enabled: boolean, resources: Array<ResourceCapacityObservation>, owners: Array<ResourceOwnerObservation>, truncated: boolean, observedAtMs: number, readOnly: boolean, };
export type OperationState = { "family": "execution", status: TaskStatus, } | { "family": "application", status: ApplicationStatus, };
export type ObservedLeaseState = "held" | "uncertain";
export type ObservedLeaseScope = "project_mutation" | "application_lifetime";
export type ExtensionRequest = { extensionVersion: number, contract: ContractRef, context: RequestContext, payload: unknown, };
export type ExtensionResponse = { extensionVersion: number, contract: ContractRef, context: RequestContext | null, result: ExtensionResult, };
export type ExtensionResult = { "kind": "data", payload: unknown, } | { "kind": "error", code: ExtensionError, message: string, };
export type ExtensionError = "unsupported_contract" | "invalid_request" | "scope_mismatch" | "query_failed";
export type ControllerReadinessProjection = { schemaVersion: number, controllerBuild: BuildIdentity, controllerGeneration: string, sessionId: string, providerBuild: BuildIdentity, providerGeneration: string, context: RequestContext, sequence: number, views: Array<ContractReadinessView>, verifications: Array<VerificationView>, truncated: boolean, };
export type RuntimeSettings = { generation: string, path: string, activeJson: string, savedJson: string, savedSha256: string, restartRequired: boolean, };
export type SaveRuntimeSettings = { generation: string, requestId: string, expectedSha256: string, json: string, };
export type SettingsSaved = { settings: RuntimeSettings, backupPath: string | null, };
export type OutputCleanupQuery = { olderThanDays: number, projectId: string | null, };
export type OutputCleanupEntry = { taskId: string, projectId: string, bytes: number, finishedAtMs: number, };
export type OutputCleanupPlan = { beforeMs: number, projectId: string | null, taskIds: Array<string>, sha256: string, };
export type OutputCleanupPreview = { plan: OutputCleanupPlan, entries: Array<OutputCleanupEntry>, bytes: number, hasMore: boolean, observedAtMs: number, };
export type ApplyOutputCleanup = { idempotencyKey: string, plan: OutputCleanupPlan, };
export type OutputCleanupResult = { idempotencyKey: string, removedTasks: number, removedBytes: number, occurredAtMs: number, };
export type HistoryKind = "task" | "import" | "workflow" | "application";
export type HistoryCursor = { createdAtMs: number, kind: HistoryKind, operationId: string, };
export type HistoryQuery = { projectId: string | null, kind: HistoryKind | null, status: string | null, search: string, before: HistoryCursor | null, };
export type HistoryEntry = { operationId: string, kind: HistoryKind, projectId: string, label: string, status: string, createdAtMs: number, finishedAtMs: number | null, workflowId: string | null, };
export type HistoryPage = { records: Array<HistoryEntry>, nextCursor: HistoryCursor | null, hasMore: boolean, observedAtMs: number, };
export type DiagnosticRequest = { taskId: string, includeCommand: boolean, includeOutput: boolean, redactValues: Array<string>, };
export type DiagnosticPreview = { taskId: string, observedAtMs: number, json: string, commandIncluded: boolean, outputIncluded: boolean, outputTruncated: boolean, };
export type StorageUsage = { taskCount: number, importCount: number, workflowCount: number, applicationCount: number, attentionCount: number, pendingAttentionCount: number, storedOutputBytes: number, journalBytes: number, walBytes: number, outputLimitBytesPerTask: number, };
export type SavedDiagnostic = { path: string, bytes: number, sha256: string, };
export type AttentionSeverity = "info" | "warning" | "error";
export type AttentionSubmission = { requestId: string, idempotencyKey: string, taskId: string, severity: AttentionSeverity, message: string, };
export type AttentionRecord = { attentionId: string, sequence: number, projectId: string, taskId: string, severity: AttentionSeverity, message: string,
/**
 * "agent_request" or "task_outcome"; never claims authenticated identity.
 */
origin: string, createdAtMs: number, acknowledgedAtMs: number | null, };
export type AttentionPage = { records: Array<AttentionRecord>, nextSequence: number, hasMore: boolean, pendingCount: number, };
export type SnapshotSource = { "kind": "git_commit", commit: string, };
export type SnapshotFile = {
/**
 * Canonical UTF-8 path with '/' separators, relative to the payload root.
 */
path: string, bytes: number, sha256: string, executable: boolean, };
export type SnapshotReuse = { path: string, basePath: string, };
export type SnapshotDelta = { snapshotId: string, manifestSha256: string, reusedFiles: Array<SnapshotReuse>, };
export type SnapshotDeltaSummary = { snapshotId: string, manifestSha256: string, reusedFiles: number, reusedBytes: number, payloadBytes: number, };
export type SnapshotPayloadChunks = { chunkBytes: number, sha256: Array<string>, };
export type SnapshotTransfer = { payloadBytes: number, chunkBytes: number, reusedBytes: number, sharedBytes: number, };
export type SnapshotManifest = { schemaVersion: number, projectId: string, snapshotId: string, source: SnapshotSource,
/**
 * payload.zip is fixed by the format; no caller-supplied filesystem path.
 */
payloadBytes: number, payloadSha256: string, payloadChunks?: SnapshotPayloadChunks, totalBytes: number, delta?: SnapshotDelta, files: Array<SnapshotFile>, };
export type SnapshotReady = { schemaVersion: number, projectId: string, snapshotId: string, manifestSha256: string, payloadSha256: string, payloadBytes: number, };
export type ImportSubmission = { protocolVersion: number, requestId: string, projectId: string, snapshotId: string, manifestSha256: string, idempotencyKey: string, timeoutMs: number, };
export type ImportRecord = { importId: string, submission: ImportSubmission, status: TaskStatus, phase: string, delta?: SnapshotDeltaSummary, transfer?: SnapshotTransfer, acceptedAtMs: number, finishedAtMs: number | null, cancelRequested: boolean, completedFiles: number, completedBytes: number, totalFiles: number | null, totalBytes: number | null, commit: string | null, sharedPath: string, workspacePath: string, reason: string | null, events: Array<JournalEvent>, };
export type SnapshotPreview = { resumable: boolean, projectId: string, snapshotId: string, manifestSha256: string, source: SnapshotSource, totalFiles: number, totalBytes: number, payloadBytes: number, sharedPath: string, workspacePath: string, files: Array<SnapshotFile>, nextOffset: number | null, payloadVerified: boolean, peerSharedPath: string | null, delta?: SnapshotDeltaSummary, };
export type PublishedSnapshot = { resumable: boolean, snapshotId: string, source: SnapshotSource | null, totalFiles: number | null, totalBytes: number | null, payloadBytes: number | null, metadataError: string | null, delta?: SnapshotDeltaSummary, };
export type PublishedSnapshotPage = { projectId: string, sharedPath: string, snapshots: Array<PublishedSnapshot>, nextOffset: number | null, };
export type VerifiedSnapshotRef = { snapshotId: string, manifestSha256: string, source: SnapshotSource, };
export type TaskStatus = "queued" | "running" | "succeeded" | "failed" | "cancelled" | "interrupted" | "indeterminate";
export type CommandSource = { "kind": "recipe", recipeId: string, arguments: Array<string>, } | { "kind": "direct", executable: string, arguments: Array<string>,
/**
 * Relative path inside the registered project. Validation belongs to core/worker.
 */
workingDirectory: string, };
export type TaskSubmission = { protocolVersion: number, requestId: string, projectId: string, idempotencyKey: string, timeoutMs: number, snapshotId?: string, command: CommandSource, };
export type ResolvedCommand = { executable: string, arguments: Array<string>, workingDirectory: string, timeoutMs: number, };
export type JournalEvent = { sequence: number, occurredAtMs: number, status: TaskStatus, summary: string, };
export type TaskRecord = { taskId: string, submission: TaskSubmission, resolvedCommand: ResolvedCommand, recipeOrigin?: RecipeOrigin, snapshot: VerifiedSnapshotRef | null, status: TaskStatus, acceptedAtMs: number, startedAtMs: number | null, finishedAtMs: number | null, processId: number | null, exitCode: number | null, reason: string | null, cancelRequested: boolean, outputBytes: number, outputTruncated: boolean, outputRemovedAtMs: number | null, removedOutputBytes: number, events: Array<JournalEvent>, };
export type TaskSummary = { taskId: string, projectId: string, status: TaskStatus, acceptedAtMs: number, };
export type OutputStream = "stdout" | "stderr";
export type OutputChunk = { sequence: number, stream: OutputStream, offset: number,
/**
 * Raw bytes: UI decodes each stream incrementally, without splitting UTF-8 characters.
 */
bytes: Array<number>, };
export type RecipeInfo = { id: string, command: ResolvedCommand, origin?: RecipeOrigin, };
export type RecipeOrigin = { recipeId: string, profileId: string | null, profileLabel: string | null, };
export type RecipeProfileInfo = { id: string, label: string, description: string, };
export type CommandHandlerInfo = { id: string, label: string, description: string, };
export type ProjectInfo = { id: string, workspaceRoot: string, allowDirectCommands: boolean, recipes: Array<RecipeInfo>, recipeProfile?: RecipeProfileInfo, };
export type ConnectionState = "connecting" | "connected" | "disconnected";
export type ControllerConnection = { url: string, state: ConnectionState, sessionId: string | null, controllerNodeId: string | null, controllerGeneration: string | null, lastConfirmedAtMs: number | null, error: string | null, };
export type ActivityLogStatus = { path: string, maxFileBytes: number, retainedArchives: number, droppedRecords: number, lastError: string | null, };
export type ControllerStatus = { instanceId: string, nodeId: string, generation: string, listenAddress: string, connected: boolean, sessionId: string | null, workerNodeId: string | null, workerGeneration: string | null, workerAddress: string | null, lastError: string | null, activityLog: ActivityLogStatus | null, };
export type ResourceRecoveryEntry = { projectId: string, operationId: string, operationKind: string, physicalBinding: boolean, reason: string, };
export type ResourceRecovery = { unresolvedCount: number, truncated: boolean, resources: Array<ResourceRecoveryEntry>, };
export type JournalInspection = { schemaVersion: number, reason: string, };
export type RequestContext = { instanceId: string, journalIncarnation: string, };
export type FencedRequest = { requestContractVersion: number, context: RequestContext, request: LocalRequest, };
export type FencedResponse = { requestContractVersion: number, outcome: FencedReplyOutcome, context: RequestContext | null, response: LocalResponse, };
export type FencedReplyOutcome = "responded" | "rejected_before_dispatch" | "unconfirmed";
export type FencedRequestInfo = { requestContractVersion: number, context: RequestContext, legacyMutationsAllowed: boolean, };
export type RecoveryCoverageInfo = { complete: boolean, reason: string, };
export type ContractRef = { id: string, version: number, };
export type ContractCatalog = { schemaVersion: number, provider: BuildIdentity, supported: Array<ContractRef>, controllerProjection?: unknown, workScheduling?: unknown, queueControl?: unknown, resourceScheduling?: unknown, };
export type ContractSchemaFingerprint = { contract: ContractRef, sha256: string, };
export type ContractSchemaCatalog = { schemaVersion: number, provider: BuildIdentity, schemas: Array<ContractSchemaFingerprint>, };
export type ProjectPolicyFingerprint = { projectId: string, sha256: string, };
export type ProjectPolicyCatalog = { schemaVersion: number, provider: BuildIdentity, projects: Array<ProjectPolicyFingerprint>, };
export type RouteRole = "adapter" | "controller" | "worker";
export type RouteTransport = "mcp_ipc_websocket" | "cli_ipc_websocket";
export type RouteHop = {
/**
 * The ordered route is adapter -> controller -> worker.
 */
role: RouteRole, nodeId: string, endpoint: string, build: BuildIdentity, };
export type PairIdentity = { schemaVersion: number, contract: ContractRef, contractSchemaSha256: string, consumer: BuildIdentity, provider: BuildIdentity, context: RequestContext, routeTransport: RouteTransport,
/**
 * Session UUID is freshness, and deliberately absent from durable identity.
 */
route: Array<RouteHop>, projectPolicy: ProjectPolicyFingerprint, };
export type BuildVerification = { build: BuildIdentity, platform: string, testSuite: string, reportSha256: string, };
export type PairVerification = { schemaVersion: number, identity: PairIdentity, consumerVerification: BuildVerification, providerVerification: BuildVerification, testProfile: string, reportSha256: string, checks: Array<string>, };
export type ReadinessReason = "unsupported_contract" | "missing_identity" | "invalid_identity" | "missing_evidence" | "invalid_evidence" | "identity_changed" | "schema_changed" | "build_unverified" | "pair_untested" | "route_not_fresh" | "policy_denied";
export type ContractReadiness = { supported: boolean, buildVerified: boolean, pairTested: boolean, enabled: boolean, reasons: Array<ReadinessReason>, };
export type ControllerAdapter = "mcp" | "cli";
export type ControllerApiRequest = { controllerContractVersion: number, adapter: BuildIdentity, adapterKind: ControllerAdapter, request: ControllerOperation, };
export type ControllerOperation = { "method": "installed_update", request: AgentUpdateRequest, } | { "method": "operation_page", request: OperationPageRequest, } | { "method": "contract_readiness", query: ContractReadinessQuery, } | { "method": "verify_pair", request: VerifyPairRequest, } | { "method": "get_verification", verificationKey: string, };
export type ContractReadinessQuery = { projectId: string, contract: ContractRef, receiptId: string | null, };
export type ContractReadinessView = { projectId: string, contract: ContractRef, identity: PairIdentity | null, readiness: ContractReadiness, receiptId: string | null, testProfile: string, controllerGeneration: string, sessionId: string | null, detail: string, };
export type ControllerApiResult = { "kind": "installed_update", reply: AgentUpdateReply, } | { "kind": "operation_page", page: OperationPage, } | { "kind": "contract_readiness", view: ContractReadinessView, } | { "kind": "verification", view: VerificationView, } | { "kind": "error", message: string, };
export type ControllerApiResponse = { controllerContractVersion: number, result: ControllerApiResult, };
export type ControllerDiagnosticsRequest = { controllerDiagnosticsVersion: number, request: ControllerDiagnosticQuery, };
export type ControllerDiagnosticsResponse = { controllerDiagnosticsVersion: number, result: ControllerDiagnosticResult, };
export type ControllerDiagnosticQuery = { "method": "controller_connections", request: ControllerConnectionsRequest, } | { "method": "operation_attribution", request: OperationAttributionRequest, } | { "method": "operation_cancellation", request: OperationAttributionRequest, };
export type ControllerDiagnosticResult = { "kind": "controller_connections", observation: ControllerConnections, } | { "kind": "operation_attribution", observation: OperationAttribution, } | { "kind": "operation_cancellation", observation: OperationCancellation, } | { "kind": "error", message: string, };
export type VerifyPairRequest = { verificationKey: string,
/**
 * Copy identity from the readiness observation when creating the operation;
 * never replace it on retry or after reconnect/recovery.
 */
identity: PairIdentity, };
export type VerificationStatus = "accepted" | "running" | "succeeded" | "failed" | "indeterminate";
export type VerificationView = { verificationKey: string, identity: PairIdentity, status: VerificationStatus, stage: string, taskIds: Array<string>, receiptId: string | null, detail: string, };
export type WorkerInfo = { protocolVersion: number,
/**
 * Open read-only update coordination metadata; it is not an install capability.
 */
updateCoordination?: unknown, contractSchemas?: unknown,
/**
 * Read-only policy fingerprints. Unknown schemas stay opaque on older hops.
 */
projectPolicies?: unknown,
/**
 * Open read-only metadata. Interpret known versions separately; a future
 * catalog must not make the entire legacy Info reply unreadable.
 */
contractCatalog?: unknown, fencedRequests?: FencedRequestInfo, recoveryCoverage?: RecoveryCoverageInfo, instanceId: string, nodeId: string, generation: string, platform: string, runtimeValidation: string, projects: Array<ProjectInfo>, commandHandlers?: Array<CommandHandlerInfo>, controllerConnection: ControllerConnection | null, snapshotImportAvailable: boolean, snapshotDeltaAvailable: boolean, snapshotResumeAvailable: boolean, workflowAvailable: boolean, workflowFeatures: Array<string>, attentionAvailable: boolean, attentionTargetsAvailable: boolean, historyAvailable: boolean, maintenanceAvailable: boolean, maintenanceError: string | null, journalRecoveryRequired: string | null,
/**
 * Physical ownership still unresolved; scoped to projects, not a global
 * journal write failure. Absent in older workers and when no lease is uncertain.
 */
resourceRecovery?: ResourceRecovery,
/**
 * Explicit read-only inspection. Persisted statuses are historical evidence,
 * not observations of live processes; restart does not enable execution.
 */
journalInspection?: JournalInspection,
/**
 * Queued/running tasks across the entire journal; None when unavailable or stale.
 */
activeTaskCount: number | null, build: BuildIdentity | null, };
export type BuildIdentity = { version: string, sourceCommit: string | null, sourceDirty: boolean, sourceManifestSha256: string | null, buildId: string, };
export type LocalRequest = { "method": "get_runtime_settings" } | { "method": "save_runtime_settings", request: SaveRuntimeSettings, } | { "method": "preview_output_cleanup", query: OutputCleanupQuery, } | { "method": "apply_output_cleanup", request: ApplyOutputCleanup, } | { "method": "history", query: HistoryQuery, } | { "method": "prepare_task_diagnostic", request: DiagnosticRequest, } | { "method": "storage_usage" } | { "method": "list_attention_events", afterSequence: number, pendingOnly: boolean, } | { "method": "acknowledge_attention_event", attentionId: string, } | { "method": "request_attention", request: AttentionSubmission, } | { "method": "list_attention", afterSequence: number, pendingOnly: boolean, } | { "method": "acknowledge_attention", attentionId: string, } | { "method": "submit_workflow", request: WorkflowSubmission, } | { "method": "list_workflows" } | { "method": "get_workflow", workflowId: string, } | { "method": "cancel_workflow", workflowId: string, } | { "method": "list_applications" } | { "method": "get_application", applicationId: string, } | { "method": "stop_application", applicationId: string, } | { "method": "read_application_log", applicationId: string, cursor: LogCursor | null, maxBytes: number, } | { "method": "list_snapshots", projectId: string, offset: number, } | { "method": "import_snapshot", request: ImportSubmission, } | { "method": "import_delta_snapshot", request: ImportSubmission, } | { "method": "list_imports" } | { "method": "get_import", importId: string, } | { "method": "cancel_import", importId: string, } | { "method": "preview_snapshot", projectId: string, snapshotId: string, offset: number, } | { "method": "info" } | { "method": "controller_status" } | { "method": "submit", request: TaskSubmission, } | { "method": "list_tasks" } | { "method": "get_task", taskId: string, } | { "method": "read_output", taskId: string, afterSequence: number, } | { "method": "cancel", taskId: string, };
export type LocalResponse = { "kind": "runtime_settings", settings: RuntimeSettings, } | { "kind": "settings_saved", saved: SettingsSaved, } | { "kind": "output_cleanup_preview", preview: OutputCleanupPreview, } | { "kind": "output_cleanup_result", result: OutputCleanupResult, } | { "kind": "history", page: HistoryPage, } | { "kind": "diagnostic", preview: DiagnosticPreview, } | { "kind": "storage_usage", usage: StorageUsage, } | { "kind": "attention_event", event: AttentionEvent, } | { "kind": "attention_events", page: AttentionEventPage, } | { "kind": "attention", attention: AttentionRecord, } | { "kind": "attention_list", page: AttentionPage, } | { "kind": "workflow", workflow: WorkflowRecord, } | { "kind": "workflows", workflows: Array<WorkflowRecord>, } | { "kind": "application", application: ApplicationRecord, } | { "kind": "applications", applications: Array<ApplicationRecord>, } | { "kind": "log", page: LogPage, } | { "kind": "snapshots", page: PublishedSnapshotPage, } | { "kind": "import", import: ImportRecord, } | { "kind": "imports", imports: Array<ImportRecord>, } | { "kind": "snapshot_preview", preview: SnapshotPreview, } | { "kind": "info", info: WorkerInfo, } | { "kind": "task", task: TaskRecord, } | { "kind": "tasks", tasks: Array<TaskSummary>, } | { "kind": "output", chunks: Array<OutputChunk>, } | { "kind": "error", message: string, } | { "kind": "controller_status", status: ControllerStatus, };
export type TaskReport = { schemaVersion: number, platform: string, task: TaskRecord, output: Array<OutputChunk>, outputComplete: boolean, };
export type CommandDraft = { workerInstanceId: string, projectId: string, workspaceRoot: string, recipeId: string | null, snapshotId?: string, executable: string,
/**
 * Preserve the text exactly, including an incomplete JSON edit.
 */
argumentsJson: string, workingDirectory: string, timeoutSeconds: string, };
export type DeliveryDraft = { workerInstanceId: string, projectId: string, workspaceRoot: string, snapshotId: string | null, };
export type DesktopDraftState = { schemaVersion: number,
/**
 * Oldest first; the last matching worker entry restores its project choice.
 */
drafts: Array<CommandDraft>, deliveryDrafts: Array<DeliveryDraft>, workflowProfiles?: Array<WorkflowProfile>, notificationPreferences: NotificationPreferences, notificationCursors?: Array<NotificationCursor>, };
export type NotificationPreferences = { popupEnabled: boolean, soundEnabled: boolean, volumePercent: number, minimumSeverity: AttentionSeverity, minimumIntervalSeconds: number, quietHoursEnabled: boolean, quietStartMinute: number, quietEndMinute: number, };
export type NotificationCursor = { workerInstanceId: string, nodeId: string, afterSequence: number, };
export type CompanionStatus = { trayReady: boolean, workerConnected: boolean, lastConfirmedAtMs: number | null, pendingCount: number | null, activeTaskCount: number | null, error: string | null, desktopUpdate: DesktopUpdateStatus | null, desktopEarlyUpdateAttempt: DesktopEarlyUpdateAttempt | null, desktopUpdateError: boolean, latestAttention: AttentionEvent | null, openTaskId: string | null, openTarget: AttentionTarget | null, openTaskSequence: number, quitRequestSequence: number, preferences: NotificationPreferences, };
export type AttentionTarget = { "kind": "task", taskId: string, } | { "kind": "workflow", workflowId: string, } | { "kind": "application", applicationId: string, workflowId: string, };
export type AttentionEvent = { attentionId: string, sequence: number, projectId: string, target: AttentionTarget, severity: AttentionSeverity, message: string, origin: string, createdAtMs: number, acknowledgedAtMs: number | null, };
export type AttentionEventPage = { records: Array<AttentionEvent>, nextSequence: number, hasMore: boolean, pendingCount: number, };
export type DesktopValidationStatus = { enabled: boolean, phase: string, step: string, completed: boolean, error: string | null, };
export type WorkflowProfile = { workerInstanceId: string, projectId: string, workspaceRoot: string, name: string, parametersJson: string, };
export type WorkflowRecipePin = { stepName: string, recipeId: string,
/**
 * Definition at acceptance. Cwd is relative until the generation is imported.
 */
command: ResolvedCommand, origin: RecipeOrigin, };
export type ReadinessProbe = { stdoutContains?: string, timeoutMs: number, netwatch?: NetwatchProbe, };
export type NetwatchProbe = { instanceId: string, runtimeDirectory: string, };
export type ArtifactSpec = { name: string,
/**
 * Relative to the project root, outside immutable snapshots.
 */
path: string, };
export type BuildArtifact = { name: string, path: string, bytes: number, sha256: string, sourceCommit: string, manifestSha256: string, buildTaskId: string, recordedAtMs: number, };
export type WorkflowSubmission = { protocolVersion: number, requestId: string, idempotencyKey: string, name: string, projectId: string, snapshotId: string, manifestSha256: string, timeoutMs: number, build: CommandSource, start: CommandSource, readiness: ReadinessProbe,
/**
 * UTF-8 application log, relative to the registered project root, outside snapshots.
 */
logPath: string, artifacts?: Array<ArtifactSpec>, };
export type WorkflowStepStatus = "pending" | "running" | "succeeded" | "failed" | "cancelled" | "skipped" | "indeterminate";
export type WorkflowStep = { stepId: string, name: string, status: WorkflowStepStatus, operationId: string | null, startedAtMs: number | null, finishedAtMs: number | null, reason: string | null, };
export type WorkflowRecord = { workflowId: string, submission: WorkflowSubmission, recipePins?: Array<WorkflowRecipePin>, status: TaskStatus, acceptedAtMs: number, finishedAtMs: number | null, cancelRequested: boolean, reason: string | null, applicationId: string | null, steps: Array<WorkflowStep>, events: Array<JournalEvent>, artifacts: Array<BuildArtifact>, };
export type ApplicationStatus = "starting" | "ready" | "stopping" | "stopped" | "exited" | "failed" | "indeterminate";
export type ApplicationRecord = { applicationId: string, workflowId: string, projectId: string, taskId: string, status: ApplicationStatus, processId: number | null, createdAtMs: number, readyAtMs: number | null, finishedAtMs: number | null, logPath: string, reason: string | null, failureReason: string | null, };
export type LogCursor = { fileIdentity: string, offset: number, prefixBytes: number, prefixSha256: string, };
export type LogPage = { applicationId: string, path: string, encoding: string, bytes: Array<number>, cursor: LogCursor, resetReason: string | null, endOfFile: boolean, };
