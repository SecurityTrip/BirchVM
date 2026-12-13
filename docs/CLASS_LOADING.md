# Loading and linking Java 8 classes

Both hosts accept version 52.0 files. The first file supplies a static entry
method. Pass individual dependencies with repeated `--class FILE` options or
use `--classpath DIR` to recursively include every class under a dedicated
directory. The directory scan excludes the entry file. Avoid symlinks.
Both commands limit inputs to 32 files and 16 MiB total. Duplicate internal
names, missing ancestors and circular inheritance fail linkage.

The Kotlin API accepts parsed files via `RuntimeLoader(files).load("pkg/Main")`.
Rust `Vm::run_classes` takes a slice of borrowed Class values in entry-first
order. File I/O is outside the core. `RuntimeClass(file)` and `Vm::run`
retain their single-file behavior. No classes are fetched during execution.
Missing symbolic references fail when resolved.

## Layout and dispatch

* Linkage supports a single superclass and multiple interfaces. A class set
  has at most 256 declared fields. An instance includes its inherited fields.
  Resolution checks the named type, its superinterfaces and then its superclass.
* Host parameters are int and host results are int or void. Guest methods
  can also pass and return instances or supported primitive arrays. Fields
  hold int or supported references. A guest receiver occupies local zero.
* Constructors and super calls use invokespecial. The built-in
  java/lang/Object constructor accepts an instance and performs no field writes.
  There is no general Java library or direct allocation of java/lang/Object.
* Virtual and interface invocation dispatch by actual receiver, method name
  and descriptor. Class declarations take priority over interface defaults.
  A more specific interface declaration hides an ancestor declaration.
  Ambiguous default implementations fail. Type tests and casts use linked
  ancestry. Arrays support their own primitive array type and Object.

## Initialization

Each host invocation starts with fresh statics. The entry class, new,
invokestatic, getstatic and putstatic trigger initialization of the resolved
owner. The VM initializes superclasses and default-bearing interfaces before
the class body. Initializing an interface directly does not initialize its
parents. Initializers execute in ordinary bounded guest frames. The original
instruction resumes with its operands intact. A recursive request on the
same guest thread can observe partially initialized fields. A failed
initializer terminates that run. Reusing the VM starts a new run.

## Boundaries

The profile assumes trusted, well-formed javac input. It lacks general
access checks, constructor-state verification, final-field enforcement,
class unloading, reflection, multiple class loaders, synchronization and
custom exceptions. The separate BVM1 image reader does not load classes or JARs. The
Kotlin parser reads modified UTF-8. Rust compares raw class-file name bytes,
so use ASCII identifiers for portable CLI calls. Unknown attributes are
length-delimited. A selected method must decode in full.

See [JVMS 8 chapter 5](https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-5.html)
and [the implemented instructions](BYTECODE.md).
