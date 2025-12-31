# Test Python file for dx-check
import os
import sys
from typing import List

def unused_function():
    pass

def main():
    x = 1
    y = 2
    print(f"Sum: {x + y}")
    
    # Unused variable
    unused_var = "test"
    
    # Star import would be bad
    # from os import *
    
if __name__ == "__main__":
    main()
