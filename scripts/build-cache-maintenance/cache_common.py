"""Manual Debian build-cache housekeeping; no runtime/data discovery."""
import contextlib
import fcntl
import hashlib
import os
from pathlib import Path
import shutil
import stat
import sys
import tempfile

FIXED = (
    "target",
    "apps/desktop/src-tauri/target",
    ".winbridge/research/actor-model/probe/target",
    ".winbridge/research/actor-fsm/probe/target",
    ".winbridge/research/netwatch-agent-pipeline/target",
)
PATTERNS = (
    ".winbridge/netwatch-validation/*/source/target",
    ".winbridge/netwatch-unix/*/project/cache",
)
_reported_opaque = set()


def repository():
    root = Path(__file__).resolve().parents[2]
    if not (root / "Cargo.toml").is_file() or not (root / "AGENTS.md").is_file():
        raise RuntimeError("Не найден корень WinBridge")
    return root


def candidates(root):
    paths = [root / name for name in FIXED]
    paths.extend(path for pattern in PATTERNS for path in root.glob(pattern))
    return sorted({path for path in paths if path.exists() or path.is_symlink()})


def protected(name):
    name = name.lower()
    return (name == "config.json" or name.endswith(".local.json")
            or ".sqlite" in name or name.endswith((".db", ".db-wal", ".db-shm", ".db-journal"))
            or name == ".env" or name.startswith(".env."))


def inspect(root, path):
    """Validate the entire tree before deletion; measure allocated bytes like du."""
    root = root.resolve()
    allowed = path in {root / name for name in FIXED} or any(
        path.match(str(root / pattern)) for pattern in PATTERNS)
    if not allowed:
        raise RuntimeError(f"Каталог вне списка кэшей: {path}")
    for node in [path, *path.parents]:
        if node == root:
            break
        if node.is_symlink():
            raise RuntimeError(f"Символическая ссылка в пути кэша: {node}")
    initial = path.stat()
    if not stat.S_ISDIR(initial.st_mode) or initial.st_dev != root.stat().st_dev:
        raise RuntimeError(f"Требуется каталог на файловой системе репозитория: {path}")
    total = 0
    seen = set()

    def visit(node):
        nonlocal total
        info = node.lstat()
        if info.st_dev != initial.st_dev or node.is_mount():
            raise RuntimeError(f"Mount внутри кэша: {node}")
        if protected(node.name):
            raise RuntimeError(f"В кэше найден config/state файл; требуется разбор: {node}")
        identity = (info.st_dev, info.st_ino)
        if identity not in seen:
            total += info.st_blocks * 512
            seen.add(identity)
        if stat.S_ISDIR(info.st_mode):
            with os.scandir(node) as entries:
                for entry in entries:
                    visit(Path(entry.path))
        elif not (stat.S_ISREG(info.st_mode) or stat.S_ISLNK(info.st_mode)):
            raise RuntimeError(f"Специальный файл внутри кэша: {node}")

    visit(path)
    return {"path": path, "bytes": total, "identity": (initial.st_dev, initial.st_ino)}


def active_processes(paths):
    if not Path("/proc/self/exe").exists():
        raise RuntimeError("Скрипт предназначен для Linux с /proc")
    found = []
    opaque = set()
    # Linux comm is limited to 15 bytes. Also recognize opaque cached test
    # executables by name when /proc denies their executable/cwd links.
    cache_names = set()
    for path in paths:
        if path.is_symlink():
            continue
        for base, _, files in os.walk(path, followlinks=False):
            for name in files:
                item = Path(base) / name
                try:
                    if item.lstat().st_mode & 0o111:
                        cache_names.add(os.fsencode(name)[:15].decode(errors="replace"))
                except FileNotFoundError:
                    continue
    for process in Path("/proc").iterdir():
        if not process.name.isdecimal():
            continue
        try:
            name = (process / "comm").read_text().strip()
            build = name in {"cargo", "rustc", "rust-analyzer", "sccache"} or name.startswith("cargo-")
            reasons = []
            if build:
                reasons.append(name)
            for field in ("exe", "cwd"):
                try:
                    target = Path(os.readlink(process / field).removesuffix(" (deleted)"))
                except PermissionError:
                    if name in cache_names or name.startswith("winbridge"):
                        reasons.append(f"{name}: недоступен {field}, возможен процесс кэша")
                    elif process.stat().st_uid == os.getuid():
                        opaque.add(f"{process.name} ({name})")
                    continue
                if any(target == path or path in target.parents for path in paths):
                    reasons.append(f"{field}={target}")
            if reasons:
                found.append(f"PID {process.name}: {', '.join(reasons)}")
        except (FileNotFoundError, ProcessLookupError):
            continue
    new_opaque = opaque - _reported_opaque
    if new_opaque:
        print("Предупреждение: /proc скрывает exe/cwd процессов: "
              + ", ".join(sorted(new_opaque)) + "; проверка неполная", file=sys.stderr)
        _reported_opaque.update(new_opaque)
    return found


def assert_idle(paths):
    busy = active_processes(paths)
    if busy:
        raise RuntimeError("Очистка запрещена: " + "; ".join(busy))


def gib(size):
    return f"{size / 2**30:.2f} GiB"


def show(root, records):
    for record in records:
        print(f"{gib(record['bytes']):>12}  {record['path'].relative_to(root)}", flush=True)
    print(f"Всего к очистке: {gib(sum(r['bytes'] for r in records))}", flush=True)
    print(f"Свободно на диске: {gib(shutil.disk_usage(root).free)}", flush=True)


@contextlib.contextmanager
def cleanup_lock(root):
    key = hashlib.sha256(os.fsencode(root)).hexdigest()[:24]
    path = Path(tempfile.gettempdir()) / f"winbridge-cache-clean-{os.getuid()}-{key}.lock"
    fd = os.open(path, os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, "r+") as handle:
        if os.fstat(handle.fileno()).st_uid != os.getuid():
            raise RuntimeError("Чужой файл блокировки очистки")
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield


def clean(root):
    if not shutil.rmtree.avoids_symlink_attacks:
        raise RuntimeError("Требуется безопасная fd-based реализация shutil.rmtree")
    with cleanup_lock(root):
        paths = candidates(root)
        # Validate ALL candidates before removing the first directory.
        records = [inspect(root, path) for path in paths]
        assert_idle(paths)
        show(root, records)
        before = shutil.disk_usage(root).free
        for record in records:
            assert_idle(paths)
            current = inspect(root, record["path"])
            if current["identity"] != record["identity"]:
                raise RuntimeError("Идентичность каталога изменилась; очистка остановлена")
            shutil.rmtree(record["path"])
            print(f"Удалён build-кэш: {record['path'].relative_to(root)}", flush=True)
        after = shutil.disk_usage(root).free
        print(f"Изменение свободного места: {gib(after - before)}", flush=True)
        print(f"Свободно после очистки: {gib(after)}", flush=True)
