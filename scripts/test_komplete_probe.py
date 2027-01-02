"""Contract tests with no CoreAudio access or external processes."""
import json
import unittest
from unittest.mock import Mock
from komplete_probe import period, validate


class PeriodTests(unittest.TestCase):
    def setUp(self):
        self.device = Mock()
        self.device.busy.return_value = False
        self.device.frames.return_value = 512
        self.device.set_frames.side_effect = self.set_size

    def set_size(self, size):
        self.device.frames.return_value = size

    def test_automatic_never_writes(self):
        with period(self.device, None, False) as sizes:
            self.assertEqual(sizes, (512, 512))
        self.device.set_frames.assert_not_called()

    def test_busy_is_refused_before_writing(self):
        self.device.busy.return_value = True
        with self.assertRaisesRegex(RuntimeError, "active"):
            with period(self.device, 128, False):
                self.fail()
        self.device.set_frames.assert_not_called()

    def test_interruption_and_success_restore_the_period(self):
        for target in (128, 256):
            with self.assertRaises(KeyboardInterrupt):
                with period(self.device, target, False):
                    self.assertEqual(self.device.frames(), target)
                    raise KeyboardInterrupt
            self.assertEqual(self.device.frames(), 512)
            with period(self.device, target, False):
                self.assertEqual(self.device.frames(), target)
            self.assertEqual(self.device.frames(), 512)

    def test_external_change_is_preserved(self):
        with self.assertRaisesRegex(RuntimeError, "external"):
            with period(self.device, 128, False):
                self.set_size(1024)
        self.device.set_frames.assert_called_once_with(128)

    def test_physical_reports_reject_slices_mixed_sizes_and_stale_viewer(self):
        gpu = {"kind": "offscreen Metal", "active": 275}
        row = dict(kind="silent CoreAudio render", channels=6, sampleRate=48000,
                   sourceRate=48000, stemRate=44100, frames=128, isSlice=False,
                   sliceFrames=0, keyLock=True, restarts=True, visualAnalysis=True,
                   confirmedStarts=120, blocks=5625)

        def check(*rows):
            return validate("\n".join(map(json.dumps, rows)), 128, 44100, True)

        self.assertEqual(check(gpu, row), [gpu, row])
        for bad in ([gpu, dict(row, frames=512)], [gpu, dict(row, isSlice=True)],
                    [gpu, row, row], [gpu, dict(row, blocks=200)], [dict(gpu, active=0), row]):
            with self.assertRaises(RuntimeError):
                check(*bad)


if __name__ == "__main__":
    unittest.main()
