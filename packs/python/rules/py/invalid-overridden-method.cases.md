# py/invalid-overridden-method — cases

### case: a plain def over an async def

```py
class Base:
    async def fetch(self): ...


class Child(Base):
    def fetch(self): ...
```

```expect
6:9 py/invalid-overridden-method
```

### case: a method over a property

```py
class Base:
    @property
    def size(self):
        return 1


class Child(Base):
    def size(self):
        return 2
```

```expect
8:9 py/invalid-overridden-method
```

### case: a property over a method

```py
class Base:
    def size(self):
        return 1


class Child(Base):
    @property
    def size(self):
        return 2
```

```expect
8:9 py/invalid-overridden-method
```

### case: the same kind

```py
class Base:
    async def fetch(self): ...

    @property
    def size(self):
        return 1


class Child(Base):
    async def fetch(self): ...

    @property
    def size(self):
        return 2
```

```expect
(none)
```

### case: a property read from another file (`follow_imports`, W-205)

```py options={"follow_imports":true}
# pkg/__init__.py
# pkg/base.py
class Base:
    @property
    def size(self):
        return 1
# pkg/child.py
from .base import Base


class Child(Base):
    def size(self):
        return 2
```

```expect
pkg/child.py:5:9 py/invalid-overridden-method
```

### case: a property read from another file, without the option

```py
# pkg/__init__.py
# pkg/base.py
class Base:
    @property
    def size(self):
        return 1
# pkg/child.py
from .base import Base


class Child(Base):
    def size(self):
        return 2
```

```expect
(none)
```
