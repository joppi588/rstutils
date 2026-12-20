# SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
#
# SPDX-License-Identifier: MIT
"""Convert reStructuredText to Docutils XML."""

from docutils.core import publish_cmdline


if __name__ == "__main__":
    publish_cmdline(writer_name="xml", description=__doc__)
