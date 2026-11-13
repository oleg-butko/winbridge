# Relative destination directory experiment (not implemented)

2026-11-13/.205, experiment/runtime-relative-rename-205, baseb86d6a6.
No API change, execution or native proof is claimed here. Keep production move
behavior and all ownership/one-use/failure guards unchanged until actual proof.

Review follow-up: no-delete directory sharing is necessary, but do not infer a
general reparse-mutation exclusion from it. Current moves pass an absolute name
and NULL RootDirectory; initial native relative-root experiment failed earlier.
Revisit the documented relative RootDirectory form in an isolated diagnostic.
Use a fresh owned source/destination per attempt: never fall back/replay the
same issued move when an API/permission variant fails.

Probe parent handles with READ_ATTRIBUTES, LIST_DIRECTORY|READ_ATTRIBUTES,
TRAVERSE|READ_ATTRIBUTES, and ADD_FILE|LIST_DIRECTORY|READ_ATTRIBUTES, retaining
compatible READ|WRITE sharing and DELETE denial. Observe actual Win32 result,
raw error, source/parent/target File IDs and full bytes/hash through original
handles. Keep Unicode leaf names, occupied destinations and original-context
partial logs. A separate private namespace case can rebind a directory spelling
while retaining its original kernel handle to test relative destination custody.
No network, GUI, installed runtime, system change or Windows-directory cleanup.

If the Win32 API form still refuses every valid relative variant, investigate
the documented NtSetInformationFile FileRenameInformation form separately;
STATUS_PENDING/unknown completion must retain the same attempt and handles.
An exploratory result is not full component/cutover proof. Any production
ownership change requires the official new full local/native gate.

References:
- [Win32 FILE_RENAME_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info)
- [Native FILE_RENAME_INFORMATION](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information)
- [NtSetInformationFile](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-ntsetinformationfile)
- [FSCTL_SET_REPARSE_POINT](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-fsctl_set_reparse_point)
