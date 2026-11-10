"""Public trace boundaries; no runtime or filesystem authority is reconstructed."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('trace_reader', Path(__file__).with_name('update-native-trace-proof.py'))
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)


class PublicTrace(unittest.TestCase):
    def test_explicit_job_array_keeps_strict_nested_contract(self):
        self.assertEqual(p.parse_json_array(b'\xef\xbb\xbf[{"identity":{"processId":11},"updateId":"one"}]'),
                         [{'identity': {'processId': 11}, 'updateId': 'one'}])
        for raw in (b'{}', b'null', b'[{"identity":{"processId":11,"processId":12}}]',
                    b'[{"birth":1.0}]', b'[{"birth":NaN}]', b'[{"token":"private"}]',
                    b'[] trailing', b' '*(p.MAX_TRACE_BYTES+1)):
            with self.subTest(raw=raw[:80]), self.assertRaises(ValueError):
                p.parse_json_array(raw)
        # An array opt-in must never loosen existing object-only contracts.
        with self.assertRaises(ValueError):
            p.parse_json(b'[]')

    def test_utf8_bom_integer_and_empty_log_are_preserved(self):
        self.assertEqual(p.parse_json(b'\xef\xbb\xbf{"message":"\xd0\x94","count":0}'), {'message': '\u0414', 'count': 0})
        self.assertEqual(p.read_text({'empty': b''}, 'empty'), '')

    def test_duplicates_nonfinite_private_and_nonobject_traces_are_refused(self):
        bad = [b'{"x":1,"x":2}', b'{"nested":{"x":0,"x":0}}', b'{"x":NaN}',
               b'{"x":Infinity}', b'{"x":1.0}', b'[]', b'null', b'{"x":"\xff"}', b'{} trailing']
        bad += [('{"nested":[{"'+key+'":null}]}').encode() for key in p.FORBIDDEN]
        for raw in bad:
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                p.parse_json(raw)

    def test_wrong_type_missing_and_oversized_bytes_are_refused(self):
        for raw in ('{}', bytearray(b'{}'), b' '*(p.MAX_TRACE_BYTES+1)):
            with self.subTest(type=type(raw)), self.assertRaises(ValueError):
                p.parse_json(raw)
        with self.assertRaises(KeyError):
            p.read_json({}, 'missing')
        with self.assertRaises(ValueError):
            p.read_text({'large': b' '*(p.MAX_TRACE_BYTES+1)}, 'large')


if __name__ == '__main__':
    unittest.main()
