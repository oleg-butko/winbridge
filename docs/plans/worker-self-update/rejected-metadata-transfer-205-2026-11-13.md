# Rejected metadata-only transfer experiment

2026-11-13/.205. EXPERIMENT ONLY; do not integrate or use the proposed
from_read_pin_checked API. No compilation/native success is claimed for it.
The prototype's assertions of continuous write denial are INCORRECT.

Review of Microsoft MS-FSA sharing checks shows that a FILE_READ_ATTRIBUTES-only
open does not participate in data/delete sharing checks. Consequently removing
FILE_SHARE_WRITE from such an open cannot bridge write denial when the original
data read handle closes. The existing parent pins using only attributes require
their own independent correction and native regression before further transfer
work. Keep the original strict no-delete read-pin contracts; do not silently
weaken them to accommodate a new constructor.

The experimental code/tests are retained only to record the rejected approach.
They are not updater authority, a supported API, a successful test, or evidence
of Windows behavior. The production move primitive remains independently at
4e70d16 on feat/updater-desktop-move-exclusion-205, under its original full gates.

References:
- https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
- https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/82b364ce-6d7b-422f-8d88-4db32eea809a
