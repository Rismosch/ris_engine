#!/usr/bin/env python3

import bibtexparser
import bibtexparser.middlewares as m
from datetime import date
from datetime import datetime
from pathlib import Path

def get_field(entry, name):
    for field in entry.fields:
        if field.key == name:
            return field.value

    return None

def format_authors(authors):
    if not authors:
        return "Unknown author"

    if len(authors) > 2:
        return f"{authors[0]} et al"

    return " and ".join(str(author) for author in authors)

def ordinal(n):
    if 11 <= n % 100 <= 13:
        suffix = "th"
    else:
        suffix = {1: "st", 2: "nd", 3: "rd"}.get(n % 10, "th")

    return f"{n}{suffix}"

def run(src_path, dst_path, log_callback=None):
    # prepare logging
    if log_callback is None:
        log = lambda msg: ()
    else:
        log = log_callback
    
    # parse BibTeX
    log(f"parse \"{src_path}\"...")
    library = bibtexparser.parse_file(
        src_path,
        append_middleware=[
            m.SeparateCoAuthors(),
            m.SplitNameParts(),
            m.MergeNameParts(style="first"),
        ],
    )

    N = len(library.entries)
    if N == 1:
        ies = "y"
    else:
        ies = "ies"

    log(f"found {N} entr{ies}!")
    len(library.entries)

    # sort entries
    log(f"sort entries...")
    type_order = {
        "book": 0,
        "incollection": 1,
        "article": 2,
        "online": 3,
        "misc": 4,
    }

    entries = sorted(
        library.entries,
        key = lambda entry: (type_order.get(entry.entry_type, 99), entry.entry_type)
    )

    # write header
    md = ""
    md += "# Bibliography\n"
    md += f"generated on {date.today().isoformat()} (YYYY-MM-DD)\n"

    # convert entries
    log(f"convert entries...")
    previous_entry_type = None
    for i, entry in enumerate(library.entries):
        # progress
        N_string = f"{N}"
        i_string = f"{i+1}"
        while len(i_string) < len(N_string):
            i_string = f" {i_string}"
        progress = f"{i_string}/{N_string}"

        # convert
        entry_type = entry.entry_type.lower()
        log(f"[{progress}] convert {entry.key} of type {entry_type}...")

        line = ""
        match entry_type:

            case "book":
                author = get_field(entry, "author")
                title = get_field(entry, "title")
                subtitle = get_field(entry, "subtitle")
                edition = get_field(entry, "edition")
                publisher = get_field(entry, "publisher")
                year = get_field(entry, "year")

                line += f"{format_authors(author)}."
                line += f" _{title}"
                if subtitle is not None:
                    line += f" - {subtitle}"
                line += "_."
                if edition is not None:
                    line += f" {ordinal(int(edition))} ed."
                line += f" {publisher},"
                line += f" {year}"

            case "online":
                author = get_field(entry, "author")
                title = get_field(entry, "title")
                entry_date = datetime.strptime(get_field(entry, "date"), "%Y-%m-%d")
                url = get_field(entry, "url")
                url_date = datetime.strptime(get_field(entry, "urldate"), "%Y-%m-%d")

                line += f"{format_authors(author)}."
                line += f" _{title}_."
                line += f" {entry_date.strftime("%b. %d, %Y")}."
                line += f" URL: {url}"
                line += f" (visited on {url_date.strftime("%d/%m/%Y")})"
            
            case _:
                line += f"WARNING unknown entry type \"{entry.entry_type}\" for {entry.key}. fields:"
                for field in entry.fields:
                    line += f"\n    - {field.key}: {field.value}"

        # write to markdown
        if previous_entry_type != entry_type:
            md += f"## {entry_type.capitalize()}\n"
            previous_entry_type = entry_type
        
        md += f"- {line}\n"

    # write file...
    log("write file...")
    with open(dst_path, "w", encoding="utf-8") as file:
        file.write(md)
    log(f"saved file to \"{dst_path}\"!")

    # done!
    log("done!")
    pass

def main():
    script_dir = Path(__file__).resolve().parent

    src_path = script_dir / "bibliography.bib"
    dst_path = script_dir / "bibliography.md"
    log = lambda msg: print(msg)

    run(src_path, dst_path, log)

    pass

if __name__ == "__main__":
    main()