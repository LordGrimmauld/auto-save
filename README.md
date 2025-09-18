`auto-save` reads stdin and attempts to infer a file type.
It will save whatever was passed in, naming the file by `auto-save_<date>_<sha256>.<extension>`.
The save directory can be adjusted by CLI flag.

Motivation for this was my screenshot script: I put screenshots taken into clipboard,
but i had no convenient way to save them to disk.
The existing workflow was `wl-paste > screenshot.png` in a terminal, which is not ideal.
