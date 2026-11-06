"""Frozen profile metadata shared by the native runner and readonly verifier."""
PROFILES = {
    'worker-authorization': dict(kind='worker_bridge_authorization_client_native_gate',meta='workerAuthorization',reader='update-worker-authorization-proof.py',verify='verify-update-worker-authorization-native.py',switch='-WorkerAuthorization',commands=1,selection='single'),
    'keeper-creation': dict(kind='keeper_creation_native_gate',meta='keeperCreation',reader='update-keeper-creation-proof.py',verify='verify-update-keeper-creation-native.py',switch='-KeeperCreation',commands=1,selection='single'),
    'lifetime-spike': dict(kind='activation_lifetime_keeper_native_gate',meta=None,reader='update-lifetime-spike-proof.py',verify='verify-update-lifetime-spike-native.py',switch='',commands=2,selection='legacy'),
    'bootstrap-exclusion': dict(kind='activation_bootstrap_exclusion_native_gate',meta='bootstrapExclusion',reader='update-lifetime-spike-proof.py',verify='verify-update-bootstrap-exclusion-native.py',switch='-BootstrapExclusion',commands=3,selection='legacy'),
    'keeper-discovery': dict(kind='keeper_discovery_native_gate',meta='keeperDiscovery',reader='update-keeper-discovery-proof.py',verify='verify-update-keeper-discovery-native.py',switch='-KeeperDiscovery',commands=1,selection='batch'),
    'keeper-probe': dict(kind='keeper_probe_native_gate',meta='keeperProbe',reader='update-keeper-probe-proof.py',verify='verify-update-keeper-probe-native.py',switch='-KeeperProbe',commands=1,selection='single'),
    'session-configs': dict(kind='original_session_configs_native_gate',meta='sessionConfigs',reader='update-session-configs-proof.py',verify='verify-update-session-configs-native.py',switch='-SessionConfigs',commands=1,selection='batch'),
    'bootstrap-support': dict(kind='bootstrap_support_native_gate',meta='bootstrapSupport',reader='update-bootstrap-support-proof.py',verify='verify-update-bootstrap-support-native.py',switch='-BootstrapSupport',commands=3,selection='batch'),
    'bootstrap-files': dict(kind='bootstrap_files_native_gate',meta='bootstrapFiles',reader='update-bootstrap-files-proof.py',verify='verify-update-bootstrap-files-native.py',switch='-BootstrapFiles',commands=2,selection='batch'),
    'bootstrap-sql': dict(kind='bootstrap_sql_timing_native_gate',meta='bootstrapSql',reader='update-bootstrap-sql-proof.py',verify='verify-update-bootstrap-sql-native.py',switch='-BootstrapSql',commands=1,selection='batch'),
    'startup-guards': dict(kind='startup_file_guards_native_gate',meta='startupGuards',reader='update-startup-guards-proof.py',verify='verify-update-startup-guards-native.py',switch='-StartupGuards',commands=2,selection='batch'),
    'keeper-launch-primitives': dict(kind='keeper_launch_primitives_native_gate',meta='keeperLaunchPrimitives',reader='update-keeper-launch-primitives-proof.py',verify='verify-update-keeper-launch-primitives-native.py',switch='-KeeperLaunchPrimitives',commands=2,selection='batch'),
    'keeper-exit': dict(kind='keeper_exit_native_gate',meta='keeperExit',reader='update-keeper-exit-proof.py',verify='verify-update-keeper-exit-native.py',switch='-KeeperExit',commands=2,selection='batch'),
}
def select(*,bootstrap=False,keeper_probe=False,bootstrap_files=False,keeper_launch=False,keeper_exit=False,bootstrap_sql=False,startup_guards=False,keeper_discovery=False,bootstrap_support=False,session_configs=False,keeper_creation=False,worker_authorization=False):
    choices=[name for flag,name in ((worker_authorization,'worker-authorization'),(keeper_creation,'keeper-creation'),(session_configs,'session-configs'),(bootstrap_support,'bootstrap-support'),(keeper_discovery,'keeper-discovery'),(bootstrap,'bootstrap-exclusion'),(keeper_probe,'keeper-probe'),(bootstrap_files,'bootstrap-files'),(keeper_launch,'keeper-launch-primitives'),(keeper_exit,'keeper-exit'),(bootstrap_sql,'bootstrap-sql'),(startup_guards,'startup-guards')) if flag]
    if len(choices)>1:raise ValueError('Choose one explicit native profile')
    name=choices[0] if choices else 'lifetime-spike'
    return dict(PROFILES[name],namespace=name)
