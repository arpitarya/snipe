# py/non-parent-init-called — cases

### case: a class that is not a base

```py
class A:
    def __init__(self):
        self.a = 1


class B:
    def __init__(self):
        A.__init__(self)
```

```expect
8:9 py/non-parent-init-called
```

### case: a base and a base's base

```py
class A:
    def __init__(self):
        pass


class B(A):
    pass


class C(B):
    def __init__(self):
        A.__init__(self)
        B.__init__(self)
```

```expect
(none)
```

### case: an open ancestry

```py
from m import Mixin


class A:
    pass


class B(Mixin):
    def __init__(self):
        A.__init__(self)
```

```expect
(none)
```

### case: a class the file does not define

```py
class B:
    def __init__(self):
        Other.__init__(self)
```

```expect
(none)
```

### case: an imported class that is not a base (`follow_imports`, W-205)

```py options={"follow_imports":true}
# pkg/__init__.py
# pkg/base.py
class Other:
    def __init__(self):
        pass


class Base:
    def __init__(self):
        pass
# pkg/child.py
from .base import Base, Other


class Child(Base):
    def __init__(self):
        Other.__init__(self)
```

```expect
pkg/child.py:6:9 py/non-parent-init-called
```

### case: an imported class that is not a base, without the option

```py
# pkg/__init__.py
# pkg/base.py
class Other:
    def __init__(self):
        pass


class Base:
    def __init__(self):
        pass
# pkg/child.py
from .base import Base, Other


class Child(Base):
    def __init__(self):
        Other.__init__(self)
```

```expect
(none)
```
