# py/overridden-final-method — cases

### case: an override

```py
from typing import final


class Base:
    @final
    def run(self): ...


class Child(Base):
    def run(self): ...
```

```expect
10:9 py/overridden-final-method
```

### case: a method that is not final

```py
class Base:
    def run(self): ...


class Child(Base):
    def run(self): ...
```

```expect
(none)
```

### case: another method

```py
from typing import final


class Base:
    @final
    def run(self): ...


class Child(Base):
    def stop(self): ...
```

```expect
(none)
```

### case: a final method read from another file (`follow_imports`, W-205)

```py options={"follow_imports":true}
# pkg/__init__.py
# pkg/base.py
from typing import final


class Base:
    @final
    def close(self):
        pass
# pkg/child.py
from .base import Base


class Child(Base):
    def close(self):
        pass
```

```expect
pkg/child.py:5:9 py/overridden-final-method
```

### case: a final method read from another file, without the option

```py
# pkg/__init__.py
# pkg/base.py
from typing import final


class Base:
    @final
    def close(self):
        pass
# pkg/child.py
from .base import Base


class Child(Base):
    def close(self):
        pass
```

```expect
(none)
```
