# Current subset

See grammar.ebnf. UTF-8 input, ASCII identifiers, decimal literals with internal single underscore separators, // comments and LF or CRLF. Newlines inside parentheses and after operators continue expressions. Arithmetic associates left. Comparisons cannot chain. All let names are unique and initialized before use. Arithmetic and ordering require Int. Equality requires identical types. Booleans print in lowercase. Each print ends with a newline.

Int is signed 64-bit. Division truncates toward zero. Remainders follow the dividend. Overflow including MIN divided by or reduced modulo -1 traps with R001. Zero divisors trap with R002. Diagnostics use one-based lines and Unicode scalar columns. Status codes are 0 success, 1 invalid source, 2 usage, 3 trap and 4 backend failure.
