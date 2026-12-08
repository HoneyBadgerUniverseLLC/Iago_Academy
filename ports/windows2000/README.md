# Iago Academy 2000

Native C89/Win32 Reversi development preview for Windows 2000 SP4 x86. Standard 8x8 board, legal move hints, automatic passes, local two-player mode, five computer search depths. Independent native implementation; not full Python edition parity. Saved games, alternate board sizes, themes and analysis remain pending.

Host test: `cc -std=c89 -pedantic engine.c test.c -o /tmp/iago2000-test && /tmp/iago2000-test`. Native VC6 command prompt: `cmd /c test-vc6.bat` then `cmd /c build-vc6.bat`. Native GUI qualification pending. MIT, same license as parent project.
