#!/usr/bin/env python3
"""Regression for transport loss after the task submission is acknowledged."""
import contextlib
import importlib.util
import io
from pathlib import Path
import time
import unittest
from unittest.mock import Mock, call

spec = importlib.util.spec_from_file_location(
    'runner', Path(__file__).with_name('run-update-service-main-native.py'))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
native = runner.load('native', 'validate-workflow-native.py')


class ObservationTests(unittest.TestCase):
    def observe(self, reader, controller, request, *, deadline=None):
        with contextlib.redirect_stderr(io.StringIO()):
            return runner.observe_read(reader, controller, '/original.sock', request,
                                       time.monotonic() + 10 if deadline is None else deadline)

    def test_lost_page_keeps_exact_task_and_cursor(self):
        request = {'method': 'read_output', 'taskId': 'accepted', 'afterSequence': 19}
        reply = {'chunks': [{'sequence': 20}]}
        reader = Mock(IncompleteIpcReply=native.IncompleteIpcReply)
        reader.call.side_effect = [TimeoutError(), native.IncompleteIpcReply(), reply]
        self.assertEqual(self.observe(reader, Mock(poll=Mock(return_value=None)), request), reply)
        self.assertEqual(reader.call.call_args_list, [call('/original.sock', request)] * 3)

    def test_contract_error_and_elapsed_budget_are_not_retried(self):
        request = {'method': 'get_task', 'taskId': 'accepted'}
        controller = Mock(poll=Mock(return_value=None))
        reader = Mock(IncompleteIpcReply=native.IncompleteIpcReply)
        reader.call.side_effect = RuntimeError('fenced context changed')
        with self.assertRaisesRegex(RuntimeError, 'context changed'):
            self.observe(reader, controller, request)
        reader.call.assert_called_once()
        reader.call.reset_mock()
        reader.call.side_effect = TimeoutError()
        with self.assertRaises(TimeoutError):
            self.observe(reader, controller, request, deadline=time.monotonic())
        reader.call.assert_called_once()

    def test_exited_controller_and_mutating_request_are_not_replayed(self):
        reader = Mock(IncompleteIpcReply=native.IncompleteIpcReply)
        reader.call.side_effect = ConnectionResetError()
        controller = Mock(poll=Mock(side_effect=[None, 0]))
        with self.assertRaisesRegex(RuntimeError, 'Fixture controller stopped'):
            self.observe(reader, controller, {'method': 'controller_status'})
        reader.call.assert_called_once()
        reader.call.reset_mock()
        with self.assertRaisesRegex(ValueError, 'non-observation'):
            self.observe(reader, controller, {'method': 'submit'})
        reader.call.assert_not_called()


if __name__ == '__main__':
    unittest.main()
