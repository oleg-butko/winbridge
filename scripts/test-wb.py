"""Offline checks for the agent CLI, never issue Windows commands."""

import unittest
from unittest.mock import patch

from wb_diag import brief


class BriefTests(unittest.TestCase):
    def test_current_checkout(self):
        # The unexpanded document paths are part of the entry contract.
        with patch.object(brief, 'git_brief', return_value='offline'):
            text = brief.render('203')
        self.assertLessEqual(len(text.encode()), 30 * 1024)
        for path, _, _ in brief.SECTIONS:
            self.assertIn('[' + path + ':', text)
        self.assertIn('[docs/agents/203.md:', text)

    def test_incident_above_first_section_is_not_lost(self):
        lines = ['# header', 'incident', '## latest', 'current', '## old', 'older']
        text, limited = brief.excerpt('docs/handoff.md', lines, None, 512)
        self.assertFalse(limited)
        self.assertIn('incident', text)
        self.assertIn('current', text)
        self.assertNotIn('older', text)

    def test_utf8_budget_whole_lines_and_visible_continuation(self):
        text, limited = brief.excerpt('d', ['раз', 'два'], None, 8)
        self.assertTrue(limited)
        self.assertIn('раз', text)
        self.assertNotIn('два', text)
        self.assertIn('d:2–2', text)

    def test_missing_or_ambiguous_section(self):
        for lines in (['## other'], ['## title', '## title']):
            with self.assertRaises(ValueError):
                brief.excerpt('d', lines, '## title', 100)

    def test_invalid_scope(self):
        with self.assertRaises(ValueError):
            brief.render('../203')
        with self.assertRaises(ValueError):
            brief.git_brief('origin/main:config')


if __name__ == '__main__':
    unittest.main()
