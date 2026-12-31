"""Bounded navigation in the local agent manual. No user-supplied paths."""

from . import ROOT
from .common import local_path, read_file, require


MANUAL = 'docs/guides/agent-diagnostics.md'
TOPICS = {
    'overview': 'Диагностика агента на Debian',
    'guide': 'Как читать справку',
    'brief': 'Начало сессии',
    'compact': 'Убрать повторы в первом чтении',
    'after': 'Повторный вход в той же сессии',
    'check-plan': 'Подбор проверок по изменениям Git',
    'summary': 'Сводка одного источника',
    'events': 'Первичная диагностика',
    'triage': 'Автоматическая первичная диагностика',
    'auto': 'Автоматический выбор подробностей',
    'windows': 'Пример с готовым Windows full',
    'totals': 'Итоги без строк',
    'interval': 'Последние совпадения и сводка за интервал',
    'compression': 'Как уменьшить повторяющиеся данные',
    'index': 'Повторные запросы без HGFS',
    'with-tests': 'Дополнить индекс результатами тестов',
    'catalog': 'Поиск событий по нескольким прогонам',
    'investigate': 'Расследование по индексу',
    'test-history': 'История одного теста',
    'tests': 'Сравнение тестов Windows',
    'test-review': 'Повторные падения и пробелы',
    'required': 'Имена из текущего профиля',
    'ignored': 'Как установить причину пропуска',
    'test-diff': 'Сравнение пары прогонов',
    'watch': 'Короткий ответ при повторном ожидании',
    'observations': 'Журнал наблюдателя',
    'checkpoint': 'Локальный checkpoint',
    'attempt-view': 'Одна попытка и несколько источников',
    'delta': 'Изменения одной попытки',
    'attempts': 'Сравнение двух попыток обновления',
    'limits': 'Ограничения',
    'cost': 'Поиск упавшего теста и стоимости проверки',
    'overlap': 'Какие команды шли одновременно',
    'module': 'Проверки конкретного модуля',
    'baseline': 'Как сравнить две группы',
    'slowdowns': 'Поиск замедлений за одно чтение',
    'build-review': 'Повторные сборки Cargo',
    'pairs': 'Поиск пар команд',
    'compare': 'Две команды одного прогона',
    'local': 'Локальный check-updater.py',
    'log': 'Отдельный лог до появления отчёта',
    'local-diff': 'Сравнение локальных прогонов',
    'docs-map': 'Проверка ссылок перед переносом',
}


def sections(lines):
    """Only ATX headings outside the manual's backtick fences delimit topics."""
    starts = {}
    fenced = False
    for i, line in enumerate(lines):
        if line.startswith('```'):
            fenced = not fenced
        elif not fenced and line.startswith(('# ', '## ', '### ')):
            title = line.split(' ', 1)[1].strip()
            require(title not in starts, 'duplicate-guide-heading')
            starts[title] = i
    require(not fenced and starts.keys() == set(TOPICS.values()), 'guide-outline-changed')
    ends = [*list(starts.values())[1:], len(lines)]
    return {title: (start, end) for (title, start), end in zip(starts.items(), ends)}


def render(topic):
    require(topic is None or topic in TOPICS, 'unknown-guide-topic')
    lines = read_file(local_path(ROOT / MANUAL), 256 * 1024).decode('utf-8').splitlines(keepends=True)
    spans = sections(lines)
    if topic is None:
        text = 'wb.py guide TOPIC\n' + ''.join(f'{key}  {title}\n' for key, title in TOPICS.items())
    else:
        title = TOPICS[topic]
        start, end = spans[title]
        text = f'[{MANUAL}:{start + 1}–{end}]\n' + ''.join(lines[start:end])
    require(len(text.encode()) <= 8192, 'guide-section-too-large')
    return text
