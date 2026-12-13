# Application image status

The desktop command consumes a set of class files. There is no .bvm format
or image loader yet. The future linker needs to resolve dependencies and
record profile requirements, entry method and memory budgets. A loader must
validate version, section ranges and references before execution. No byte
layout is reserved by this document.
