// Test TypeScript file for dx-check
interface User {
    name: string;
    age: number;
}

console.log("TypeScript test");
debugger;

const user: User = {
    name: "John",
    age: 30
};

var oldStyle = "bad";

if (user.age == 30) {
    console.warn("Age match");
}

function processUser(u: User): void {
    eval("console.log(u)");
}
