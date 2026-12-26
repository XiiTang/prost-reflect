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
imports previously accepted. The existing rollback preserves earlier files.
An iterative public import walk keeps private dependencies out of scope.
Missing files and invalid indices still use their existing errors for
acyclic graphs. No cancellation, timeout, close or retry path changes.

prost-reflect/tests/imports.rs covers cycles, rollback, a deep graph, shared
imports and transitive visibility across batches. Run with cargo nextest run
-p prost-reflect --all-features --test imports.
