// Test Go file for dx-check
package main

import "fmt"

func main() {
    x := 1
    y := 2
    fmt.Println("Sum:", x+y)
    
    // Unused variable
    unused := "test"
    _ = unused
}
