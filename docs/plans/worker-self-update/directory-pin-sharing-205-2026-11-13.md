# Windows directory pins must participate in sharing checks

2026-11-13/.205, fix/windows-directory-pin-sharing-205, base4e70d16.
Review found a real gap: FILE_READ_ATTRIBUTES-only handles were described as
denying directory rename/delete by omitting FILE_SHARE_DELETE. Windows sharing
checks ignore metadata-only access; such an open is not that physical boundary.
No native result for this correction has been obtained yet.

Central pin_directory_handle requests FILE_LIST_DIRECTORY|FILE_READ_ATTRIBUTES,
shares READ|WRITE, and omits DELETE. PinnedDirectory's entire ancestor chain,
runtime move destination ancestors, shutdown state directory and state-backup
parent use it. Readonly directory_identity/attributes probes stay metadata-only:
they observe identity and claim no name exclusion. A required directory-list
access denial fails closed; no ACL, service, firewall or system change is made.

Windows regressions demonstrate the metadata-only counterexample, refuse a
preexisting DELETE owner, block actual DELETE opens and renames at every private
ancestor, and permit child writes/listing. Empty state/backup parent tests avoid
accidental assistance from no-delete child file handles. Full Windows profile
now explicitly runs source_files::tests; directory/move regressions precede the
slow updater unit group without omitting or weakening any other full check.

The rejected continuous-write-denial metadata transfer is preserved only on
experiment/desktop-metadata-transfer-205 at16af68b. Do not integrate its API/tests.
Its metadata hold cannot bridge sharing denial after releasing the original
data reader. Existing strict no-delete read pins are not weakened. Future typed
desktop/keeper/launcher transfer still needs an independently sound lifecycle.

Earlier GUI Save/Exit/reopen proof is not a proof of directory rename exclusion.
The pending4e70d16 component run does not contain these new regressions/fix.
Runtime replacement/keeper desktop guards and public install remain disabled.

References:
- [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)
- [MS-FSA sharing checks](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/8c0e3f4f-0729-49f4-a14d-7f7add593819)
