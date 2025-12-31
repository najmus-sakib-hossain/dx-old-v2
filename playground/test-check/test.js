// Test JavaScript file for dx-check
console.log("Hello World");
debugger;

var x = 1;
let y = 2;

if (x == y) {
    console.warn("Equal");
}

eval("alert('bad')");

with (document) {
    write("test");
}

function unused() {
    const z = 3;
    return z;
}
