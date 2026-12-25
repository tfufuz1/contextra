#!/usr/bin/env python3
"""Startet `colab-mcp` so, dass die Verbindung das Contextra-Messnotebook öffnet.

`colab-mcp` öffnet fest das leere Notebook (`SCRATCH_PATH`); ein Schalter dafür fehlt.
Dieser Starter ersetzt den Pfad vor dem Start. Token und Port bleiben je Lauf zufällig.

Einmal je Rechner: `uv tool install git+https://github.com/googlecolab/colab-mcp`.
Anderes Notebook (z. B. eigene Drive-Kopie): `CONTEXTRA_COLAB_NOTEBOOK=/drive/<id>`.
"""

import os
import sys
from pathlib import Path

NOTEBOOK = "/github/tfufuz1/contextra/blob/main/tools/bench/contextra_colab.ipynb"
INSTALLATION = Path.home() / ".local/share/uv/tools/colab-mcp"


def main() -> None:
    python = INSTALLATION / "bin/python"
    if Path(sys.prefix) != INSTALLATION:
        if not python.exists():
            sys.exit(
                "colab-mcp fehlt: uv tool install git+https://github.com/googlecolab/colab-mcp"
            )
        os.execv(python, [str(python), str(Path(__file__).resolve()), *sys.argv[1:]])

    os.environ.setdefault("BROWSER", "firefox")
    import colab_mcp
    from colab_mcp import session

    if not hasattr(session, "SCRATCH_PATH"):
        sys.exit("colab-mcp hat sich geändert: SCRATCH_PATH fehlt, Starter anpassen")
    session.SCRATCH_PATH = os.environ.get("CONTEXTRA_COLAB_NOTEBOOK", NOTEBOOK)
    colab_mcp.main()


if __name__ == "__main__":
    main()
