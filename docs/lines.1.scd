LINES(1)

# NAME

lines - print specific lines from a file or stream

# SYNOPSIS

*lines* [OPTIONS] <file>...

# DESCRIPTION

The lines utility prints specific lines from a file or stream. Think of it as a more specific
version of *head* or *tail*.

## OPTIONS

*-n* [N, S:E, S+C], *--lines* [N, S:E, S+C]
	Which lines to print. *N* prints one line. *S:E* prints lines S through E. S+C prints lines S
	through S+C.

*-z*, *--nulls*
	Both input and output will use null as a separator rather than newline.

*-p*, *--perfile*
	Line counts are total by default; setting this flag changes that to a per-file basis. For
	example, `-p -n 4` will print out the fourth line of each file.

# LICENSE

Copyright 2026 Elf M. Sternberg

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the “Software”), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES
OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

# AUTHORS

Written by Elf M. Sternberg <elf.sternberg@gmail.com>
