# py/bad-super-call — cases

### case: another class of the file

```py
class Base:
    def run(self):
        pass


class Child(Base):
    def run(self):
        super(Base, self).run()
```

```expect
8:15 py/bad-super-call
```

```fixed
class Base:
    def run(self):
        pass


class Child(Base):
    def run(self):
        super(Child, self).run()
```

### case: the enclosing class and no arguments

```py
class Base:
    pass


class Child(Base):
    def run(self):
        super(Child, self).run()
        super().run()
```

```expect
(none)
```

### case: a class the file does not define

```py
class Child(Base):
    def run(self):
        super(Other, self).run()
```

```expect
(none)
```

### case: an imported class named in super() (`follow_imports`, W-205)

```py options={"follow_imports":true}
# pkg/__init__.py
# pkg/base.py
class Parent:
    def run(self):
        pass
# pkg/child.py
from .base import Parent


class Child(Parent):
    def run(self):
        super(Parent, self).run()
```

```expect
pkg/child.py:6:15 py/bad-super-call
```

### case: an imported class named in super(), without the option

```py
# pkg/__init__.py
# pkg/base.py
class Parent:
    def run(self):
        pass
# pkg/child.py
from .base import Parent


class Child(Parent):
    def run(self):
        super(Parent, self).run()
```

```expect
(none)
```
