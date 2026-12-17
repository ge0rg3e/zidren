"""Offline tests for resuming a partial crates.io release."""
from email.utils import parsedate_to_datetime
from unittest import TestCase
from unittest.mock import MagicMock, patch

from scripts import release


def cargo_result(code, *lines):
    process = MagicMock()
    process.__enter__.return_value = process
    process.stdout = lines
    process.returncode = code
    return process


class ReleaseTests(TestCase):
    @patch.object(release.subprocess, "Popen")
    @patch.object(release, "is_published", return_value=True)
    def test_completed_release_needs_no_upload(self, published, cargo):
        release.publish(release.ROOT, "0.3.0", {}, False)
        cargo.assert_not_called()

    @patch.object(release.time, "sleep")
    @patch.object(release.subprocess, "Popen")
    @patch.object(release, "is_published")
    def test_retry_respects_server_time_and_refreshes_index(self, published, cargo, sleep):
        date = "Thu, 17 Dec 2026 10:00:08 GMT"
        published.side_effect = lambda name, version: (
            name == "zidren-router" or (sleep.called and name == "zidren-core")
        )
        cargo.side_effect = [
            cargo_result(101, f"error (status 429 Too Many Requests): Please try again after {date} and see ..."),
            cargo_result(0),
        ]
        with patch.object(release.time, "time", return_value=parsedate_to_datetime(date).timestamp() - 60):
            release.publish(release.ROOT, "0.3.0", {}, False)
        sleep.assert_called_once_with(65)
        first, second = [call.args[0] for call in cargo.call_args_list]
        self.assertIn("zidren-router", first)
        self.assertNotIn("zidren-core", first)
        self.assertIn("zidren-core", second)
        self.assertIn("zidren-router", second)
        self.assertNotIn("zidren", second)

    @patch.object(release.subprocess, "Popen")
    @patch.object(release, "is_published", return_value=False)
    def test_other_errors_stop_immediately(self, published, cargo):
        cargo.return_value = cargo_result(101, "status 400 Bad Request")
        with self.assertRaises(SystemExit) as error:
            release.publish(release.ROOT, "0.3.0", {}, False)
        self.assertEqual(error.exception.code, 101)
        cargo.assert_called_once()
