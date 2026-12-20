# py/inconsistent-mro — cases

### case: a base before its subclass

```py
class A: ...


class B(A): ...


class C(A, B): ...
```

```expect
7:7 py/inconsistent-mro
```

### case: the subclass first

```py
class A: ...


class B(A): ...


class C(B, A): ...
```

```expect
(none)
```

### case: independent bases and imported ones

```py
from m import X


class A: ...


class B: ...


class C(A, B, X): ...
```

```expect
(none)
```

### case: a diamond

```py
class A: ...


class B(A): ...


class C(A): ...


class D(B, C): ...
```

```expect
(none)
```

### case: a base read from another file (`follow_imports`, W-205)

```py options={"follow_imports":true}
# pkg/__init__.py
# pkg/base.py
class A:
    pass


class B(A):
    pass
# pkg/child.py
from .base import A, B


class C(A, B):
    pass
```

```expect
pkg/child.py:4:7 py/inconsistent-mro
```

### case: a base read from another file, without the option

```py
# pkg/__init__.py
# pkg/base.py
class A:
    pass


class B(A):
    pass
# pkg/child.py
from .base import A, B


class C(A, B):
    pass
```

```expect
(none)
```
