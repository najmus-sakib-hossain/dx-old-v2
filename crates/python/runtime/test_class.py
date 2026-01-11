class Dog:
    def __init__(self, name):
        self.name = name
    def bark(self):
        return 'Woof! I am ' + self.name

d = Dog('Rex')
print(d.bark())
