mod dataTypes;
use dataTypes::dataTypes;

fn main() {
    let mut x = 100;
    println!("The Value of X is {x}");

    x = 101;
    println!("Value of x changed to {x}");



    //CONST variables

    //should be annoted with the type during the declaration
    //the value can never change
    // can be declared in any scope
    
    const VALUE_OF_PIE:u32 = 314;


    //Shadowing

    //a immutable declared with let can be redeclared any number of times
    let a = 100;
    println!("The current value of variable a is {a}");
    let a = a+100;
    println!("The value of a after it is redeclared and added by 100 with the previous valur of a is {a}");

    let a = a+100;
    println!("The value of a after it is redeclared for the second time and added by 100 with the previous valur of a is {a}");


    //During redeclaration you can change the type of the variable But
    let abc = "Hello";
    let abc = abc.len();


    //when a variable is mutable you cannot change the type of the variable
    let mut xyz = "Hello";
    // xyz = xyz.len();

    dataTypes();

}
