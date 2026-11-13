# Directory sharing review proof and remaining integration

2026-11-13/.205: directory sharing review fix is under final integration
validation on fix/windows-archive-pin-sharing-205. SDK26 Rust source5a5c6e4
passed full local1333/18ignored/140groups+contracts/TS/UI and MSVC Clippy.
Native task4b8dc8e9/run20261113-194905-45f6d02f succeeded0;31 files twice,
reportSHA8bb0114bfec763677dbd859e0c590b845786c8a59e88471910221e31caa23a77.
Directory5, runtime custody7, updater588, publication20 and worker-control34
passed; no GUI/network/install. Debian7240065024→7517835264;
Windows25446694912→25243295744. Ordinary worker48/gen24c3972c active0 healthy
unchanged after full. Main remains23eb932 pending related full integration.

C# archive helper935c963 now requests LIST_DIRECTORY too. Native policy
ab4aa178-5d63-4de1-a40b-d940f46d5d0a/run20261113-200554-3f00574d passed15
including empty-directory and ancestor rename exclusion, all four actual Jobs,
links/collisions/unknown data, original retirement and stable path reuse. Actual
child exit/Jobs confirmed; no GUI/network/install; all contexts retained.

Compiler source helper87468cd had the same metadata-only defect and is fixed.
Native file-only probe6fdd11f3-df14-4462-98ad-ac22edc271ff/
run20261113-200620-0661bb4b passed3: same-ID rename after release, ancestor/child
writes, preexisting DELETE refusal. No process/network/runtime/GUI action in
its cases and no Windows context deletion. Fresh full native87468cd task
5e8a10e6-3dc7-4806-a7f2-306c488b1d46/run20261113-200635-591f7bbf is still
running. Do not credit earlier full proof to this later compiler-helper source.
Next: verify this exact full result, then explicit SDK26 Main33 with three
independent frozen source pins in fixed runtime-test-205; old204 untouched.
No typed SDK27 desktop/keeper/launcher handoff or public installation claim.
