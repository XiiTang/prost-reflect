# Boundless patches on prost-reflect 0.16.5

## File imports

Upstream [#209](https://github.com/andrewhickman/prost-reflect/issues/209)
is open. Reassess at each release and retire the patch when upstream rejects
cycles and resolves transitive public imports without recursive expansion.

Boundless uses DescriptorPool in src/protocols/grpc/descriptors.rs for
connect and addDescriptors. Upstream follows already visited public imports,
which can abort the Server on cycles, repeat shared paths exponentially and
miss types behind a second public edge. Checking the active file path before
resolution returns a DescriptorError for cyclic imports, including ordinary
imports previously accepted. Rollback must preserve earlier files and extension lookups as described below.
An iterative public import walk keeps private dependencies out of scope.
Missing files and invalid indices still use their existing errors for
acyclic graphs. No cancellation, timeout, close or retry path changes.

prost-reflect/tests/imports.rs covers cycles, rollback, a deep graph, shared
imports and transitive visibility across batches. Run with cargo nextest run
-p prost-reflect --all-features --test imports.

## Extension lookup after rollback

Rejecting a file import cycle returns through DescriptorPoolOffsets::rollback.
Upstream 0.16.5 filters each message's extension indices by the old number
of messages. A pool with one message and two extensions loses the second
lookup after a failed addition. Use the old extension count, matching the
extension table truncation. The error and the other rollback steps stay
unchanged.

Boundless stages additions on a cloned pool in Descriptors::merge and
discards it on failure. The fix preserves the original descriptors for
callers that reuse the failed pool directly. The imports test
rollback_preserves_existing_extensions looks up both extensions again
after cycle rejection. Recheck upstream at each release and retire this
patch when rollback preserves extension indices. Issue #209 concerns
the import cycle, not the pre-existing rollback defect.
