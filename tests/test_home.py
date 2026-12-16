import importlib
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch


class Home(unittest.TestCase):
    def test_old_save_folder_moves_to_new_name(self):
        from afk_sh import engine

        with tempfile.TemporaryDirectory() as d:
            old = Path(d) / ".eclipse-idle"
            old.mkdir()
            (old / "party.json").write_text("{}")
            with patch.object(Path, "home", return_value=Path(d)):
                with patch.object(engine, "LEGACY_HOME", old):
                    home = engine.default_home()
            self.assertEqual(home, Path(d) / ".afk-sh")
            self.assertTrue((home / "party.json").exists())
            self.assertFalse(old.exists())

    def test_env_override_wins(self):
        with patch.dict(os.environ, {"AFK_HOME": "/tmp/afk-test-home"}):
            from afk_sh import engine

            importlib.reload(engine)
            self.assertEqual(engine.HOME, Path("/tmp/afk-test-home"))
        importlib.reload(engine)


if __name__ == "__main__":
    unittest.main()
