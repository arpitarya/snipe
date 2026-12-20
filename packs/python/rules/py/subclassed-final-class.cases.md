# py/subclassed-final-class — cases

### case: a subclass

```py
from typing import final


@final
class Base: ...


class Child(Base): ...
```

```expect
8:7 py/subclassed-final-class
```

### case: a class that is not final

```py
class Base: ...


class Child(Base): ...
```

```expect
(none)
```

### case: the qualified decorator

```py
import typing


@typing.final
class Base: ...


class Child(Base): ...
```

```expect
8:7 py/subclassed-final-class
```

### case: a final class read from another file (`follow_imports`, W-205)

```py options={"follow_imports":true}
# pkg/__init__.py
# pkg/base.py
from typing import final


@final
class Sealed:
    pass
# pkg/child.py
from .base import Sealed


class Open(Sealed):
    pass
```

```expect
pkg/child.py:4:7 py/subclassed-final-class
```

### case: a final class read from another file, without the option

```py
# pkg/__init__.py
# pkg/base.py
from typing import final


@final
class Sealed:
    pass
# pkg/child.py
from .base import Sealed


class Open(Sealed):
    pass
```

```expect
(none)
```
