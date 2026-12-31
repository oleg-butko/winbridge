"""Prepare paired Rust reading exercises from a pinned Git snapshot. Read-only."""
import argparse
from dataclasses import dataclass
import subprocess
import sys

from wb_diag import source_review
from wb_diag.common import DiagnosticError, encode, require


REV = '0ea5a659263b6d3222abbd7b421aca5f58f65780'


@dataclass(frozen=True)
class Case:
    path: str
    name: str
    narrow: int
    wide: int
    question: str
    extra: tuple[str, ...] = ()


CASES = {
    'L': Case('modules/log-reader/src/lib.rs', 'reset_reason', 4, 18,
              'Курсор корректен. Файл заменили более коротким, изменилась его идентичность. '
              'Какая причина сброса победит и откуда начнётся чтение? Когда обнаруживается перезапись?'),
    'C': Case('apps/worker/src/store/cancellation.rs', 'record_cancellation', 5, 20,
              'Два разных допустимых автора пытаются записать отмену одной операции одного вида. '
              'Может ли второй вызов record_cancellation заменить автора? Что произойдёт при неверном авторе?'),
    'Q': Case('apps/worker/src/store/queue_control.rs', 'require_root_admission', 5, 20,
              'Политика лимитов не задана. Что проверяется до быстрого допуска нового корня? '
              'Какой результат при паузе приёма, если чтение состояния и счётчиков успешно?',
              ('apps/worker/src/store/queue_control.rs:150-165', 'crates/core/src/queue_control.rs:3-14')),
    'R': Case('apps/worker/src/recovery.rs', 'latch_named', 5, 20,
              'В каком порядке latch_source создаёт маркеры? Чем завершается открытие второго '
              'маркера при AlreadyExists и при другой ошибке открытия? Меняется ли существующий файл?',
              ('apps/worker/src/recovery.rs:65-68',)),
    'W': Case('modules/workspace-sync/src/lib.rs', 'read_bounded', 3, 12,
              'Как отличают достижение лимита чтения от превышения? Может ли этот вызов '
              'опубликовать ready.json после несовпадения при обратном чтении manifest.json.part?'),
    'F': Case('crates/transport/src/supervisor.rs', 'read_bounded', 3, 14,
              'После отправки запроса получен заголовок ответа нулевой или чрезмерной длины. '
              'Будет ли прочитана полезная нагрузка? Что известно о принятии запроса и допустим ли повтор?'),
}


def load(case, width, before=None):
    args = [case.name, '--path', case.path, '--around', str(width)]
    page, size, _ = source_review.request(REV, args, before=before)
    require(page['next'] is None and page['selectedLines'] > 0, 'study-incomplete')
    return page, size


def supplement(case):
    require(case.extra, 'study-no-supplement')
    args = [item for spec in case.extra for item in ('--lines', spec)]
    page, size, _ = source_review.request(REV, args)
    require(page['next'] is None and page['blocks'], 'study-incomplete')
    return page, size


def compact_arm(key):
    return 'AB'[list(CASES).index(key) % 2]


def packet(key, arm):
    case = CASES[key]
    first, _ = load(case, case.narrow)
    second, _ = load(case, case.wide, first if arm == compact_arm(key) else None)
    return '\n'.join([
        f'Задание {key}. Только чтение. Используйте только выданные страницы.',
        case.question,
        'Укажите путь и строки, цепочку решений и границы вывода. Если доказательств мало, '
        'назовите недостающий участок. Если нужно повторно увидеть вторую страницу целиком, '
        'отдельно запросите её. Не запускайте приложение и не меняйте код.',
        'В blocks читайте lines от start. В windows читайте parts от start. '
        'Строка занимает один номер, объект seen означает столько последовательных строк '
        'по тому же пути и номерам из первой страницы.',
        encode(first), encode(second),
    ])


def verify():
    rows = {}
    for key, case in CASES.items():
        first, size = load(case, case.narrow)
        full, normal = load(case, case.wide)
        delta, small = load(case, case.wide, first)
        require(small < normal and encode(source_review.expand(first, delta)) == encode(full),
                'study-restore-failed')
        extra = 0
        if case.extra:
            more, extra = supplement(case)
            require(source_review.locations(full).isdisjoint(source_review.locations(more)),
                    'study-duplicate-supplement')
        rows[key] = dict(compactArm=compact_arm(key), first=size, full=normal, compact=small,
                         reused=delta['reusedLines'], supplement=extra)
    return dict(commit=REV, live=False, cases=rows, restored=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument('--packet', choices=CASES, help='give this question and its two pages to one reader')
    action.add_argument('--repeat', choices=CASES, help='full second page only')
    action.add_argument('--extra', choices=[k for k, case in CASES.items() if case.extra],
                        help='additional evidence for the coordinator')
    action.add_argument('--verify', action='store_true', help='verify both versions and report byte counts')
    parser.add_argument('--arm', choices=('A', 'B'), help='required with --packet only')
    args = parser.parse_args()
    if bool(args.arm) != bool(args.packet):
        parser.error('use --arm only and always with --packet')
    try:
        if args.packet:
            print(packet(args.packet, args.arm))
        elif args.repeat:
            case = CASES[args.repeat]
            print(encode(load(case, case.wide)[0]))
        elif args.extra:
            print(encode(supplement(CASES[args.extra])[0]))
        else:
            print(encode(verify()))
    except (DiagnosticError, OSError, ValueError, subprocess.SubprocessError, KeyError, TypeError) as exc:
        reason = str(exc) if isinstance(exc, DiagnosticError) else 'study-failed'
        print(encode(dict(live=False, error=reason)), file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
