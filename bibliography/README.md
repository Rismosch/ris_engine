# Bibliography

This subdirectory attempts to gather all the sources I've looked at while developing ris_engine.

## Build
To build the bibliography, you require python. The script requires the dependency `bibtexparser` [link](https://pypi.org/project/bibtexparser/).

Create a virtual environment, install the package, and run the script:

```bash
python -m venv .venv
.venv/bin/pip install bibtexparser
.venv/bin/python3 bib_to_md.py 
```