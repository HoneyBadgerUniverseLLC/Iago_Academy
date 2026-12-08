@echo off
if not exist build mkdir build
cl /nologo /O1 /MT /W3 /Febuild\Iago2000.exe engine.c win32.c user32.lib gdi32.lib /link /subsystem:windows,5.0 /machine:ix86
if errorlevel 1 exit 1
exit 0
