#!/usr/bin/env python3
"""Tests of tools/original/host.py's record of the original's holder (#1398): one original on the machine, a host that
finds a live host's record refuses naming its holder, and a record whose host is gone is taken over; and of
`new-game`'s options (#4474): a difficulty above the levels that the choice offers a new hero is refused.

Example
  uv run python -I -m unittest discover -s tools/original -p "test_*.py"

Dependencies: frida, Pillow (pyproject.toml), as host.py imports them; Windows.
"""
import json, os, struct, subprocess, sys, tempfile, time, unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parent))
import host  # noqa: E402


def record(pid, holder='opensacred-test'):
    return {'holder': holder, 'branch': 'infra/1398-original-holder', 'worktree': 'C:/w',
            'pid': pid, 'since': time.time()}


class Holder(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.dir.name, 'OpenSacred', 'original-holder.json')

    def tearDown(self):
        self.dir.cleanup()

    def held(self):
        with open(self.path, encoding='utf-8') as f:
            return json.load(f)

    def test_a_free_original_is_taken(self):
        mine = record(os.getpid())
        host.claim(mine, self.path)
        self.assertEqual(self.held(), mine)

    def test_a_live_holder_is_named_in_the_refusal(self):
        other = subprocess.Popen([sys.executable, '-I', '-c', 'import time; time.sleep(60)'])
        try:
            host.claim(record(other.pid, 'opensacred-e7'), self.path)
            with self.assertRaises(SystemExit) as refused:
                host.claim(record(os.getpid()), self.path)
            self.assertIn('opensacred-e7', str(refused.exception))
            self.assertIn('infra/1398-original-holder', str(refused.exception))
            self.assertEqual(self.held()['pid'], other.pid)
        finally:
            other.kill()
            other.wait()

    def test_a_record_whose_host_is_gone_is_taken_over(self):
        gone = subprocess.Popen([sys.executable, '-I', '-c', 'pass'])
        gone.wait()
        host.claim(record(gone.pid), self.path)
        mine = record(os.getpid())
        host.claim(mine, self.path)
        self.assertEqual(self.held(), mine)

    def test_a_record_being_written_refuses_and_an_old_unreadable_one_is_taken_over(self):
        os.makedirs(os.path.dirname(self.path))
        Path(self.path).write_bytes(b'')
        with self.assertRaises(SystemExit) as refused:
            host.claim(record(os.getpid()), self.path)
        self.assertIn('right now', str(refused.exception))
        old = time.time() - 2 * host.HOLDER_WRITING
        os.utime(self.path, (old, old))
        mine = record(os.getpid())
        host.claim(mine, self.path)
        self.assertEqual(self.held(), mine)

    def test_a_host_removes_its_own_record_alone(self):
        mine = record(os.getpid())
        host.claim(mine, self.path)
        host.release(dict(mine, since=mine['since'] + 1), self.path)
        self.assertTrue(os.path.exists(self.path))
        host.release(mine, self.path)
        self.assertFalse(os.path.exists(self.path))

    def test_the_holder_reads_as_words(self):
        words = host.holding(record(1234))
        self.assertEqual(words, 'opensacred-test (branch infra/1398-original-holder, worktree C:/w, host pid 1234)')
        unnamed = dict(record(1234), holder=None)
        self.assertEqual(host.holding(unnamed), 'branch infra/1398-original-holder (worktree C:/w, host pid 1234)')
        detached = dict(record(1234), holder=None, branch=None)
        self.assertEqual(host.holding(detached), 'a host given no --holder (worktree C:/w, host pid 1234)')


class NewGame(unittest.TestCase):
    def test_bronze_by_default_and_silver_taken(self):
        options = host.parse_new_game('')
        self.assertEqual((options.hero, options.difficulty), ('seraphim', 'bronze'))
        options = host.parse_new_game('--class dwarf --difficulty silver --name Brok --skip-tutorial')
        self.assertEqual((options.hero, options.difficulty, options.name, options.skip_tutorial),
                         ('dwarf', 'silver', 'Brok', True))

    def test_a_level_a_new_hero_is_not_offered_is_refused(self):
        for level in ('gold', 'platinum', 'niobium'):
            with self.assertRaises(ValueError) as refused:
                host.parse_new_game(f'--difficulty {level}')
            self.assertIn(f'bronze and silver alone, not {level}', str(refused.exception))
            self.assertIn('--import SLOT', str(refused.exception))

    def test_an_imported_hero_takes_any_level_and_no_class(self):
        options = host.parse_new_game('--import 0 --difficulty niobium --leave-open')
        self.assertEqual((options.slot, options.hero, options.difficulty, options.leave_open),
                         (0, None, 'niobium', True))
        self.assertIsNone(host.parse_new_game('--class dwarf').slot)
        for line in ('--import 0 --class dwarf', '--import 7 --name Brok', '--import 8', '--import x'):
            with self.assertRaises(ValueError):
                host.parse_new_game(line)

    def test_an_unknown_level_or_option_is_refused(self):
        for line in ('--difficulty copper', '--class orc', '--fast'):
            with self.assertRaises(ValueError):
                host.parse_new_game(line)

    def test_the_levels_offered_read_as_words(self):
        self.assertEqual(host.offered(1), 'bronze')
        self.assertEqual(host.offered(2), 'bronze and silver')
        self.assertEqual(host.offered(5), 'bronze, silver, gold, platinum and niobium')


class Export(unittest.TestCase):
    def test_a_slot_and_the_overwrite(self):
        options = host.parse_export('3')
        self.assertEqual((options.slot, options.overwrite), (3, False))
        self.assertTrue(host.parse_export('0 --overwrite').overwrite)
        for line in ('', '8', 'x', '1 2', '1 --force'):
            with self.assertRaises(ValueError):
                host.parse_export(line)


class Wins(unittest.TestCase):
    def test_a_level_or_all(self):
        self.assertEqual(host.parse_win('all'), [0, 1, 2, 3, 4])
        self.assertEqual(host.parse_win(' Platinum '), [3])
        self.assertEqual(host.parse_win('bronze'), [0])
        for line in ('', 'copper', 'gold silver'):
            with self.assertRaises(ValueError):
                host.parse_win(line)

    def test_the_wins_read_as_words(self):
        self.assertEqual(host.won([0, 1, 0, 2, 0, 0]), 'silver 1, platinum 2')
        self.assertEqual(host.won([0] * 6), 'none')
        self.assertEqual(host.won([0, 0, 0, 0, 0, 3]), '5 3')


def amh(level, kind, wins, at=0x200):
    """A hero file of the AMH layout (docs/02 §9) holding a summary section alone, after an unrelated section."""
    data = bytearray(at + host.SUMMARY_WINS + 16)
    data[:3] = b'AMH'
    struct.pack_into('<III', data, host.AMH_TABLE, 0xC4, at - 0x20, 0x10)
    struct.pack_into('<III', data, host.AMH_TABLE + 12, host.AMH_SUMMARY, at, len(data) - at)
    struct.pack_into('<II', data, at, level, kind)
    data[at + host.SUMMARY_WINS:at + host.SUMMARY_WINS + len(wins)] = bytes(wins)
    return bytes(data)


class HeroFiles(unittest.TestCase):
    def test_the_summary_is_read(self):
        summary = host.hero_summary(amh(12, 8, [1, 0, 3, 0, 0, 0]))
        self.assertEqual(summary, {'level': 12, 'class': 8, 'wins': [1, 0, 3, 0, 0, 0]})
        self.assertEqual(host.hero_words(summary), 'the dwarf of level 12, who won bronze 1, gold 3')

    def test_a_file_without_a_summary_has_none(self):
        self.assertIsNone(host.hero_summary(b'PAX' + amh(1, 1, [])[3:]))
        self.assertIsNone(host.hero_summary(b'AMH'))
        cut = bytearray(amh(1, 1, []))
        struct.pack_into('<I', cut, host.AMH_TABLE + 12, 0xC5)
        self.assertIsNone(host.hero_summary(bytes(cut)))
        self.assertEqual(host.hero_words(None), 'no summary')

    def test_the_file_names_of_the_slots(self):
        self.assertEqual(int(host.HERO_FILE.fullmatch('Hero03.pax').group(1)), 3)
        self.assertEqual(int(host.HERO_FILE.fullmatch('hero06.PAX').group(1)), 6)
        self.assertIsNone(host.HERO_FILE.fullmatch('hero6.pax'))


def control(name, rect, alias=None, field=None, children=(), **more):
    return {'name': name, 'alias': alias, 'class': 'cUI_Button2', 'field': field, 'rect': list(rect), 'shown': True,
            'enabled': True, 'children': list(children), **more}


class Controls(unittest.TestCase):
    WINDOWS = [
        control('UI_WND_TASKBAR', (0, 676, 1024, 92), children=[control('UI_BTN_BACK', (1, 2, 3, 4))]),
        control('DEFAULT_BUSYDLG', (0, 0, 0, 0), field=0x144, children=[
            control('DEFAULT_BUTTON', (384, 424, 76, 37), alias='first', field=0x238),
            control('DEFAULT_BUTTON', (564, 424, 76, 37), alias='second', field=0x17C)]),
        control('UI_CHARACTER', (0, 0, 1024, 768), children=[
            control('UI_BTN_BACK', (368, 698, 96, 37), field=0x39C),
            control('UI_WND_GRANNY', (35, 320, 120, 320), alias='pedestal0', field=0x1B4)])]

    def test_a_control_is_found_by_its_name_alias_or_field_within_its_window(self):
        find = host.find_control
        self.assertEqual(find(self.WINDOWS, 'UI_CHARACTER', 'ui_btn_back')['rect'], [368, 698, 96, 37])
        self.assertEqual(find(self.WINDOWS, 'DEFAULT_BUSYDLG', 'first')['field'], 0x238)
        self.assertEqual(find(self.WINDOWS, 'DEFAULT_BUSYDLG', 'Second')['field'], 0x17C)
        self.assertEqual(find(self.WINDOWS, 'UI_CHARACTER', '+0x1b4')['alias'], 'pedestal0')
        # Of two controls of one name the last one is taken.
        self.assertEqual(find(self.WINDOWS, 'DEFAULT_BUSYDLG', 'DEFAULT_BUTTON')['alias'], 'second')
        self.assertIsNone(find(self.WINDOWS, 'UI_WND_TASKBAR', 'first'))
        self.assertIsNone(find(self.WINDOWS, 'UI_CHARACTER', '+0x238'))

    def test_a_control_with_no_name_matches_no_name_and_reads_as_none(self):
        # The agent gives no name for a control of a class never named, the net portrait (#5335).
        windows = [control(None, (0, 0, 0, 0), field=0xCC, children=[control(None, (5, 6, 7, 8), field=0x10)]),
                   *self.WINDOWS]
        find = host.find_control
        self.assertEqual(find(windows, 'UI_CHARACTER', 'ui_btn_back')['rect'], [368, 698, 96, 37])
        self.assertIsNone(find(windows, 'None', 'None'))
        self.assertIsNone(find(windows, 'UI_WND_TASKBAR', '+0x10'))
        self.assertEqual(host.control_line(windows[0]), '(no name) cUI_Button2 0,0 0x0 +0xcc')
        with self.assertRaises(RuntimeError):
            host.choice_control({'controls': [control(None, (0, 0, 1, 1))]}, 'none')

    def test_a_control_reads_as_a_line(self):
        back, granny = self.WINDOWS[2]['children']
        self.assertEqual(host.control_line(back), 'UI_BTN_BACK cUI_Button2 368,698 96x37 +0x39c')
        self.assertEqual(host.control_line(granny), 'UI_WND_GRANNY (pedestal0) cUI_Button2 35,320 120x320 +0x1b4')
        self.assertEqual(host.control_line(dict(back, enabled=False, field=None, name='')),
                         '(no name) cUI_Button2 368,698 96x37 greyed')
        self.assertEqual(host.middle([368, 698, 96, 37]), (416, 716))

    def test_the_choice_finds_its_controls_and_a_class_pedestal(self):
        choice = {'mode': 0, 'figure': -1, 'controls': [
            control('UI_BTN_ACCEPT', (560, 698, 96, 37), field=0x398),
            control('UI_WND_GRANNY', (35, 320, 120, 320), alias='pedestal0', slot=0, level=1, hero_class=5,
                    wins=[0] * 6),
            control('UI_WND_GRANNY', (170, 220, 100, 290), alias='pedestal1', slot=1, level=1, hero_class=8,
                    wins=[0] * 6)]}
        self.assertEqual(host.choice_control(choice, 'ui_btn_accept')['field'], 0x398)
        self.assertEqual(host.choice_control(choice, 'PEDESTAL1')['slot'], 1)
        self.assertEqual(host.class_pedestal(choice, 'dwarf')['slot'], 1)
        with self.assertRaises(RuntimeError):
            host.choice_control(choice, 'UI_BTN_BACK')
        with self.assertRaises(RuntimeError):
            host.class_pedestal(choice, 'mage')

    def test_the_saved_heroes_are_listed_in_the_import(self):
        pedestals = [control('UI_WND_GRANNY', (0, 0, 1, 1), alias=f'pedestal{slot}', slot=slot, level=level,
                             hero_class=kind, wins=wins)
                     for slot, level, kind, wins in ((0, 1, 1, [0, 0, 0, 1, 0, 0]), (1, 0, 0, [0] * 6),
                                                     (6, 29, 8, [0] * 6))]
        combo = {'class': 'cUI_Combobox', 'rect': [448, 606, 128, 37], 'shown': False, 'open': False, 'levels': 5,
                 'chosen': 0, 'hovered': -1}
        lines = host.choice_lines({'mode': host.IMPORT_MODE, 'figure': -1, 'combo': combo, 'controls': pedestals})
        self.assertEqual(lines[0], f'the choice: mode {host.IMPORT_MODE}, figure -1')
        self.assertIn('hidden, bronze, silver, gold, platinum and niobium offered, bronze chosen, closed', lines[1])
        self.assertEqual(lines[2:], ['pedestal0: seraphim of level 1, won platinum 1',
                                     'pedestal6: dwarf of level 29, won none'])
        self.assertEqual(len(host.choice_lines({'mode': 0, 'figure': 1, 'combo': combo, 'controls': pedestals})), 2)

    def test_the_rows_of_the_difficulty_list(self):
        self.assertEqual(host.list_row([448, 606, 128, 37], 0), (512, 644))
        self.assertEqual(host.list_row([448, 606, 128, 37], 4), (512, 732))


class FakeList:
    """The choice of the hero's difficulty's list as the agent reads it, answering the driver's input as the
    original's does (docs/re/menus.md, "The choice of the hero"): a press within 36 columns right of the bar opens it,
    the open list finds a row under the cursor over the bar's columns and 21 rows from the row 634, 22 apart, a
    press while it is open chooses the row found and closes it, and a press on Back leaves the choice."""

    BACK = [368, 698, 96, 37]

    def __init__(self, levels, chosen=0):
        self.combo = {'class': 'cUI_Combobox', 'rect': [448, 606, 128, 37], 'shown': True, 'open': False,
                      'levels': levels, 'chosen': chosen, 'hovered': -1}
        self.clicks = []
        self.shown = True

    def choice(self):
        if not self.shown:
            return None
        back = {'name': 'UI_BTN_BACK', 'alias': None, 'class': 'cUI_Button2', 'field': 0x39c, 'rect': self.BACK,
                'shown': True, 'enabled': True}
        return {'field': 0x134, 'mode': 1, 'figure': 1, 'combo': dict(self.combo), 'controls': [back]}

    def row(self, x, y):
        return next((i for i in range(self.combo['levels'])
                     if 448 <= x <= 576 and 634 + 22 * i <= y <= 654 + 22 * i), -1)

    def input(self, params):
        c = self.combo
        if 'move' in params:
            c['hovered'] = self.row(*params['move']) if c['open'] else -1
        if 'click' in params:
            x, y = params['click']
            self.clicks.append((x, y))
            if c['open']:
                if c['hovered'] != -1:
                    c['chosen'] = c['hovered']
                c['open'] = False
            elif 576 <= x <= 612 and 606 <= y <= 643:
                c['open'] = True
            elif 368 <= x < 464 and 698 <= y < 735:
                self.shown = False


class ChooseDifficulty(unittest.TestCase):
    def host(self, agent):
        driver = host.Host(SimpleNamespace(game_dir='.'), journal=None)
        driver.agent = agent
        return driver

    def options(self, line):
        return host.parse_new_game(line)

    def test_silver_is_hovered_then_pressed(self):
        agent = FakeList(levels=2)
        said = self.host(agent).choose_difficulty(self.options('--difficulty silver'), 'the seraphim')
        self.assertEqual(agent.combo['chosen'], 1)
        self.assertFalse(agent.combo['open'])
        self.assertEqual(len(agent.clicks), 2)
        self.assertIn('chosen in the list of bronze and silver', said)

    def test_a_level_chosen_already_is_left(self):
        agent = FakeList(levels=2)
        said = self.host(agent).choose_difficulty(self.options(''), 'the seraphim')
        self.assertEqual((agent.combo['chosen'], agent.clicks), (0, []))
        self.assertIn('already', said)

    def test_a_level_the_list_does_not_offer_goes_back(self):
        agent = FakeList(levels=1)
        with self.assertRaises(RuntimeError) as refused:
            self.host(agent).choose_difficulty(self.options('--difficulty silver'), 'the seraphim')
        self.assertIn('the seraphim is offered bronze alone, not silver', str(refused.exception))
        self.assertEqual(agent.clicks, [host.middle(FakeList.BACK)])
        self.assertFalse(agent.shown)


if __name__ == '__main__':
    unittest.main()
