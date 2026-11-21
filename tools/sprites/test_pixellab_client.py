import base64
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import urllib.request

import pixellab_client as client
from remove_bg import write_png


class PixelLabClientTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        for folder in ("jobs", "candidates"):
            (self.root / folder).mkdir()
        self.entry = dict(name="units-northern-archer", request="request.json", endpoint="/create-image-pro-flash")
        (self.root / "request.json").write_text(json.dumps(dict(image_size=dict(width=32, height=32))))
        png = self.root / "input.png"
        write_png(png, 32, 32, [(0, 0, 0, 0)] * 1023 + [(10, 100, 20, 255)])
        self.completed = dict(status="completed", last_response=dict(image=dict(base64=base64.b64encode(png.read_bytes()).decode())))

    def test_saved_candidate_is_not_charged_again(self):
        with patch.object(client, "api", side_effect=[dict(background_job_id="job", status="processing"), self.completed]) as api:
            client.generate(self.root, self.entry)
            self.assertEqual(api.call_count, 2)
        with patch.object(client, "api") as api:
            client.generate(self.root, self.entry)
            api.assert_not_called()

    def test_uncertain_submission_is_not_automatically_retried(self):
        with patch.object(client, "api", side_effect=TimeoutError):
            with self.assertRaises(TimeoutError):
                client.generate(self.root, self.entry)
        with patch.object(client, "api") as api:
            with self.assertRaisesRegex(RuntimeError, "uncertain submission"):
                client.generate(self.root, self.entry)
            api.assert_not_called()

    def test_resumes_submitted_job_after_interrupted_poll(self):
        with patch.object(client, "api", side_effect=[dict(background_job_id="job", status="processing"), TimeoutError]):
            with self.assertRaises(TimeoutError):
                client.generate(self.root, self.entry)
        with patch.object(client, "api", return_value=self.completed) as api:
            client.generate(self.root, self.entry)
            api.assert_called_once_with("GET", "/background-jobs/job")

    def test_download_redirect_does_not_forward_api_key_to_another_host(self):
        req = urllib.request.Request("https://api.pixellab.ai/mcp/images/job/download", headers={"Authorization": "Bearer test-value"})
        redirected = client.SafeRedirects().redirect_request(req, None, 302, "", {}, "https://storage.example/image.png")
        self.assertIsNone(redirected.get_header("Authorization"))


if __name__ == "__main__":
    unittest.main()
