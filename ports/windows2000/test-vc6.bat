@echo off
if not exist build mkdir build
cl /nologo /MT /W3 /Febuild\test.exe engine.c test.c /link /subsystem:console,5.0 /machine:ix86
if errorlevel 1 exit 1
build\test.exe
if errorlevel 1 exit 1
exit 0
