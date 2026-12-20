#!/usr/bin/env python3
"""Tests of tools/stack/issues.py's order, with no `gh`: the earliest milestone first (none counts in it), then the
priority (none counts as Medium), then the type, then the number; a held or a blocked issue is left out with why;
the issues without a priority that `default` writes.

Example
  uv run python -I -m unittest discover -s tools/stack -p "test_*.py"

Dependencies: standard library.
"""
import sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import issues as tool  # noqa: E402


def issue(number, milestone='M6 Playable', priority=None, kind='Bug', blocked=()):
    """An issue as `issues.gather` gives it; `blocked` the (number, state) of the issues that block it."""
    return {'number': number, 'title': f'Issue {number}', 'state': 'OPEN', 'assignees': [],
            'milestone': {'title': milestone} if milestone else None, 'priority': priority,
            'issueType': {'name': kind} if kind else None,
            'blockedBy': {'nodes': [{'number': n, 'title': 'Another', 'state': s} for n, s in blocked]}}


MILESTONES = tool.milestone_order([{'number': 9, 'title': 'M7 HD'}, {'number': 12, 'title': 'Someday'},
                                   {'number': 4, 'title': 'M6 Playable'}, {'number': 15, 'title': 'M10 Mods'}])


def numbers(issues, held=lambda issue: []):
    queue, _ = tool.order(issues, MILESTONES, held)
    return [issue['number'] for issue in queue]


class Order(unittest.TestCase):
    def test_the_milestones_go_by_their_number_and_the_rest_last(self):
        self.assertEqual(MILESTONES, ['M6 Playable', 'M7 HD', 'M10 Mods', 'Someday'])

    def test_the_earliest_milestone_first_and_none_counts_in_it(self):
        issues = [issue(1, 'M7 HD', 'Urgent'), issue(2, None), issue(3, 'M10 Mods'), issue(4)]
        self.assertEqual(numbers(issues), [2, 4, 1, 3])

    def test_the_priority_before_the_type_and_none_counts_as_medium(self):
        issues = [issue(1, priority='Low', kind='Deps'), issue(2, kind='Feature'), issue(3, priority='High'),
                  issue(4, priority='Medium', kind='Docs'), issue(5, priority='Urgent', kind='Feature')]
        self.assertEqual(numbers(issues), [5, 3, 4, 2, 1])

    def test_the_type_before_the_number(self):
        kinds = ('Feature', 'Bug', 'Research', 'Docs', 'Infra', 'Deps')
        issues = [issue(number, kind=kind) for number, kind in enumerate(kinds, 1)]
        self.assertEqual(numbers(issues), [6, 5, 4, 3, 2, 1])
        self.assertEqual(numbers([issue(9), issue(8)]), [8, 9])

    def test_a_held_or_a_blocked_issue_is_left_out_with_why(self):
        issues = [issue(1), issue(2, blocked=[(1, 'OPEN')]), issue(3, blocked=[(7, 'CLOSED')]), issue(4)]
        queue, out = tool.order(issues, MILESTONES, lambda issue: ['the branch bug/4-x'] if issue['number'] == 4
                                else [])
        self.assertEqual([issue['number'] for issue in queue], [1, 3])
        self.assertEqual([(issue['number'], reasons) for issue, reasons in out],
                         [(2, ['blocked by #1 (Another)']), (4, ['the branch bug/4-x'])])


class Default(unittest.TestCase):
    def test_the_issues_without_a_priority_of_those_given_or_all(self):
        levels = {7: None, 3: 'High', 5: None, 9: 'Medium'}
        self.assertEqual(tool.unset(levels), [5, 7])
        self.assertEqual(tool.unset(levels, {7, 3, 11}), [7])
        self.assertEqual(tool.unset(levels, {3}), [])


if __name__ == '__main__':
    unittest.main()
