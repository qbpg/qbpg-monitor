"""Exercise verified updates without network access or system-wide changes."""
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("updater", Path(__file__).parents[1] / "packaging/update.py")
updater = importlib.util.module_from_spec(spec)
spec.loader.exec_module(updater)


class Updates(unittest.TestCase):
    def test_release_order_and_invalid_tags(self):
        self.assertLess(updater.version_key("v0.1.0-alpha.9"), updater.version_key("v0.1.0-alpha.10"))
        self.assertLess(updater.version_key("v0.1.0-rc.2"), updater.version_key("v0.1.0"))
        self.assertIsNone(updater.version_key("../../bin"))

    def test_checksum_is_required(self):
        data = b"release"
        digest = hashlib.sha256(data).hexdigest()
        updater.verify("archive.tar.gz", data, f"{digest}  ./archive.tar.gz\n")
        with self.assertRaises(ValueError):
            updater.verify("archive.tar.gz", b"tampered", f"{digest}  archive.tar.gz\n")
        with self.assertRaises(ValueError):
            updater.verify("archive.tar.gz", data, "")

    def exercise(self, machine="x86_64", corrupt=False, incompatible=False):
        target = "aarch64" if machine == "aarch64" else "x86_64"
        name = f"qbpg-monitor-0.1.0-alpha.6-{target}-unknown-linux-gnu.tar.gz"
        contents = b"#!/bin/sh\nexit 1\n" if incompatible else b"#!/bin/sh\nprintf 'qbpg 0.1.0-alpha.6\\n'\n"
        stream = io.BytesIO()
        with tarfile.open(fileobj=stream, mode="w:gz") as archive:
            member = tarfile.TarInfo("qbpg")
            member.size = len(contents)
            archive.addfile(member, io.BytesIO(contents))
        data = stream.getvalue()
        base = f"https://github.com/{updater.REPOSITORY}/releases/download/v0.1.0-alpha.6/"
        release = {"tag_name": "v0.1.0-alpha.6", "draft": False, "prerelease": True, "assets": [{"name": item, "state": "uploaded", "browser_download_url": base + item} for item in [name, "SHA256SUMS"]]}
        manifest = f"{hashlib.sha256(data).hexdigest()}  {name}\n".encode()
        requested = []
        def request(url, limit):
            requested.append(url)
            if url == updater.API:
                return json.dumps([release]).encode()
            if url == base + "SHA256SUMS":
                return manifest
            self.assertEqual(url, base + name)
            return data + b"corrupt" if corrupt else data
        with tempfile.TemporaryDirectory() as directory:
            installed = Path(directory) / "qbpg"
            installed.write_bytes(b"old-installation")
            installed.chmod(0o755)
            with patch.object(updater.platform, "machine", return_value=machine), patch.object(updater.platform, "system", return_value="Linux"), patch.object(updater, "request", side_effect=request):
                if corrupt or incompatible:
                    with self.assertRaises((ValueError, updater.subprocess.SubprocessError)):
                        updater.main("0.1.0-alpha.5", str(installed), "en")
                    self.assertEqual(installed.read_bytes(), b"old-installation")
                else:
                    updater.main("0.1.0-alpha.5", str(installed), "fr")
                    self.assertEqual(installed.read_bytes(), contents)
                    self.assertTrue(os.access(installed, os.X_OK))
                self.assertFalse(list(Path(directory).glob(".qbpg-update-*")))
        return requested

    @unittest.skipUnless(os.name == "posix", "Linux executable replacement")
    def test_archive_update_for_both_architectures(self):
        self.exercise()
        self.exercise(machine="aarch64")

    def test_corruption_preserves_old_installation(self):
        self.exercise(corrupt=True)

    @unittest.skipUnless(os.name == "posix", "Linux executable probe")
    def test_incompatible_binary_preserves_old_installation(self):
        self.exercise(incompatible=True)


if __name__ == "__main__":
    unittest.main()
