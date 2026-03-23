use std::rc::{Rc, Weak};

#[allow(unused_variables)] // This line allows the code to have unused variables without generating compiler warnings

//#[derive(Debug)] // This line automatically implements the Debug trait for the Person struct, which allows us to print instances of the struct using the {:?} format specifier in println! macros.

fn data_types_example() -> ()
{
    //. integer data types in Rust include: //!default is i32
    //signed integers
    let x: i8 = 5; // This is a 8-bit signed integar variable that can hold values from -128 to 127
    let y: i16 = 10; // This is a 16-bit signed integer variable that can hold values from -32,768 to 32,767
    let z: i32 = 15; // This is a 32-bit signed integer variable that can hold values from -2,147,483,648 to 2,147,483,647
    let a: i64 = 20; // This is a 64-bit signed integer variable that can hold values from -9,223,372,036,854,775,808 to 9,223,372,036,854,775,807
    let z: i128 = 25; // This is a 128-bit signed integer variable that can hold values from -170,141,183,460,469,231,731,687,303,715,884,105,728 to 170,141,183,460,469,231,731,687,303,715,884,105,727
    let s_arch: isize = 30; // This is a signed integer variable that is the same size as the architecture of the computer (32-bit or 64-bit)

    //unsigned integers
    let b: u8 = 25; // This is a 8-bit unsigned integer variable that can hold values from 0 to 255
    let c: u16 = 30; // This is a 16-bit unsigned integer variable that can hold values from 0 to 65,535
    let d: u32 = 35; // This is a 32-bit unsigned integer variable that can hold values from 0 to 4,294,967,295
    let e: u64 = 40; // This is a 64-bit unsigned integer variable that can hold values from 0 to 18,446,744,073,709,551,615
    let f: u128 = 45; // This is a 128-bit unsigned integer variable that can hold values from 0 to 340,282,366,920,938,463,463,374,607,431,768,211,455
    let u_arch: usize = 50; // This is an unsigned integer variable that is the same size as the architecture of the computer (32-bit or 64-bit)

    //x = b //this would fail because x is a signed integer and b is an unsigned integer, and they are not compatible types
    //let v: u16 = 28_u8 //this would fail because v is a 16-bit unsigned integer and 28_u8 is a 8-bit unsigned integer, and they are not compatible types
    let v: u16 = 28_u8 as u16; // This line successfully converts the 8-bit unsigned integer 28_u8 to a 16-bit unsigned integer and assigns it to the variable v //! as

    //floating-point data types in Rust include: //!default is f64
    let f: f32 = 3.14; // This is a 32-bit
    let g: f64 = 2.14; // This is a 64-bit floating-point variable named g with a value of 2.71828

    assert_eq!(f as f32 + g as f32, 5.28 as f32); // This line checks if the sum of f and g equals 5.28, which will pass

    //MAX
    println!("The maximum value of i8 is: {}", i8::MAX); // This line prints the maximum value of the i8 data type, which is 127

    //MIN
    println!("The minimum value of i8 is: {}", i8::MIN); // This line prints the minimum value of the i8 data type, which is -128
    


    //char data type in Rust is used to represent a single Unicode scalar value, which can be a letter, a number, a symbol, or even an emoji.
    let c: char = 'A'; // This is a char variable named c with a value of 'A'
    let d: char = '😊'; // This is a char variable named d with a value of '😊'

    let s1 = std::mem::size_of::<char>(); // This line returns the size of the char data type in bytes, which is //!4 bytes
    
    println!("The size of char is: {} bytes", s1);


    //boolean data type in Rust is used to represent a value that can be either true or false.
    let t: bool = true; // This is a boolean variable named t with a value
    let f: bool = false; // This is a boolean variable named f with a value of false

    let s2 = std::mem::size_of::<bool>(); // This line returns the size of the bool data type in bytes, which is 1 byte
    
    println!("The size of bool is: {} bytes", s2);


    //unit type in Rust is a special type that has only one value, which is () and it is used to indicate that a function does not return any meaningful value.
    let u: () = (); // This is a unit type variable named u with a value
    let s3 = std::mem::size_of::<()>(); // This line returns the size of the unit type in bytes, which is 0 bytes
    println!("The size of unit type is: {} bytes", s3);

}







fn integer_example()  -> ()
{
    let x: i32 = 5; // This is a integer variable named x with a value of 5
    let y: i32 = 10; // This is another integer variable named y with a value of 10
    let _z: i32 = 15; // This is a integer variable named z with a value of 15, but it is not used in the code (_) 
    // is used to indicate that a variable is intentionally unused, which can help prevent compiler warnings about unused variables.
    
    //assert_eq!(x, 15); // This line checks if x equals 5, which will not pass
    assert_eq!(x + y, 15); // This line checks if the sum of x and y equals 15;
    assert!(matches!(x, 0..=9)); // This line checks if x matches the pattern of being between 0 and 9 inclusive, which will pass
    
    let mut a: i32 = 20; // This is a mutable integer variable named a with a value of 20
    println!("The value of a is: {}", a); // This line prints the value of a, which is 20

    a = 25; // This line changes the value of a to 25   //!mutaion
    println!("The new value of a is: {}", a); // This line prints the value of a, which is now 25

    let x: i32 = 30; // This is a new integer variable named x with a value of 30, which shadows the previous x variable //! shadowing & rebinding
    println!("The value of the new x is: {}", x);
    //shadowing allows us to reuse the same variable name in a new scope, effectively hiding the previous variable with the same name
    //rebinding allows us to change the value of a variable without changing its type, while shadowing allows us to create a new variable with the same name and a different type or value
}








fn string_example()  -> ()
{
    let name: &str = "Alice"; // This is a string slice variable named name with a value of "Alice"
    println!("The size of the string slice is: {} bytes", std::mem::size_of_val(name)); // ! 5 bytes, which is the size of the string slice itself, not the size of the string data it points to
    print_greeting(name);

    let s1: String = String::from("Hello");
    println!("The size of the String is: {} bytes", std::mem::size_of_val(&s1)); // ! 24 bytes, which is the size of the String struct itself (ptr + len + capacity (3 * 8 bytes(64 bits) ) ), not the size of the string data it contains
    print_greeting(&s1); // This line passes a reference to the String variable s1
    //print_greeting(s1); // !This line passes the String variable s1 by value, which will move the ownership of the string data to the print_greeting function, and it will no longer be valid to use s1 after this line

    //ptr is used to pass a reference to the String variable s1, which allows the print_greeting function to access the string data without taking ownership of it, and it also allows the function to accept both string slices and String variables as arguments, since they can both be dereferenced to a string slice.
    //len is used to get the length of the string data contained in the String variable s1, which is 5 bytes for the string "Hello"
    //capacity is used to get the total capacity of the String variable s1, which is the amount of memory allocated for the string data, and it can be greater than or equal to the length of the string data, depending on how the String was created and modified.

    // !move
    let s2 = s1;
    println!("The value of s2 is: {}", s2); // This line prints the value of s2, which is "Hello"
    //println!("The value of s1 is: {}", s1); // This line will cause a compile-time error because s1 has been moved to s2, and it is no longer valid to use s1 after the move

    // !copy
    let s3 = s2.clone(); // This line creates a new String variable named s3 that is a clone of s2, which means it has the same string data as s2 but is a separate instance in memory
    println!("The value of s3 is: {}", s3);


    let s4 = String::from("Hello world");
    let hello: &str = &s4 [0..5]; // This line creates a string slice named hello that references the first 5 characters of the String variable s4, which is "Hello"
    let world: &str = &s4 [6..11]; // This line creates a string slice named world that references the characters from index 6 to 10 of the String variable s4, which is "world"
    println!("The value of hello is: {}", hello);
    println!("The value of world is: {}", world);

    // ?concatination
    let a = String::from("Hello");
    let a2 = String::from("Hello");
    let b = String::from("world");
    let c = a + " " + b.as_str(); // !first element needs to be a String, and the rest must be string slices, 
    let d = a2 + &b;
    // !so we can use the as_str method to convert the String variable b to a string slice. or we can reference b as &b to get a string slice reference to the String variable b.
    println!("The value of c is: {}", c);
    println!("The value of d is: {}", d);

    //to convert a string slice to a String, we can use the to_string method or the String::from function. For example:
    let s5: &str = "Hello";
    let s6: String = s5.to_string(); // This line converts the string slice s5 to a String variable named s6 using the to_string method
    let s7: String = String::from(s5); // This line converts the string slice s5 to a String variable named s7 using the String::from function
    println!("The value of s6 is: {}", s6);
    println!("The value of s7 is: {}", s7);

}

fn print_greeting(name: &str)  -> ()
{
    println!("Hello, {}!", name); // This function takes a string slice as an argument and prints a greeting message
}













fn tuple_example()  -> ()
{
    let (name, age, gpa) = ("Ahmed", 30, 3.83); // This is a tuple variable named person that contains a string slice and an integer
    println!("Name: {}, Age: {}, GPA: {}", name, age, gpa); // This line prints the values of name, age and gpa from the tuple

    let(name,..) = ("Mohamed", 30, 3.83); // This is a tuple variable named person that contains a string slice and an integer
    println!("Name: {}", name); // This line prints the value of name from the tuple, while ignoring the other values using ..

    // !indexing
    let person: (&str, i32, f64) = ("Sara", 25, 3.9); // This is a tuple variable named person that contains a string slice and an integer
    println!("Name: {}, Age: {}, GPA: {}", person.0, person.1, person.2); // This line prints the values of name, age and gpa

    // !destructuring
    let (name, age, gpa) = person; // This line destructures the tuple variable person into three separate variables named name, age and gpa, which can be used to access the individual values of the tuple more conveniently
    println!("Name: {}, Age: {}, GPA: {}", name, age, gpa); // This line prints the values of name, age and gpa from the destructured tuple
}














fn array_example()  -> ()
{
    let arr: [i32; 5] = [1, 2, 3, 4, 5]; // [ , ] first type of the elements in the array, and the second is the number of elements in the array. The values of the array are specified within square brackets, and they are separated by commas.
    println!("The array is: {:?}", arr); // This line print s the array // ? is used to print the array in a debug format, which shows the contents of the array


    for (i, v) in arr.iter().enumerate() // !to print wit index
    {
        println!("The index is: {}, and the value is: {}", i + 1, v); // This line prints the index and value of each element in the array using the enumerate method, which returns an iterator that yields pairs of index and value for each element in the array
    }


    println!("The size of the array is: {}", std::mem::size_of_val(&arr)); // This line returns the size of the array in bytes, // !which is 20 bytes (5 integers * 4 bytes each)

    let arr2 : [i32; 100] = [0; 100]; // This line creates an array of 100 integers, all initialized to 0, using the syntax [value; count]
    println!("arr2 is: {:?}", arr2);

    //accessing elements
    println!("The first element of the array is: {}", arr[0]); // This line accesses the first element of the array arr using the index 0, which is 1
    println!("The first element of the array is: {}", arr.get(0).unwrap()); // This line accesses the first element of the array arr using the get method, which returns an Option type that can be unwrapped to get the value, which is 1


    //slices
    let slice: &[i32] = &arr[1..4]; // This line creates a slice of the array arr that includes the elements from index 1 to 3 (2, 3, 4)
    println!("The slice is: {:?}", slice); //length not known at compile time, so it is a dynamically sized type that can be used to reference a portion of an array or other collection without taking ownership of the data.
    // !Both pointer and lenngth are of usize type, which is an unsigned integer type that is the same size as the architecture of the computer (32-bit or 64-bit), and it is used to represent the size of a collection or the length of a slice in bytes. The pointer is used to reference the starting address of the slice, while the length is used to determine how many elements are in the slice.

    println!("The size of the slice is: {}", std::mem::size_of_val(slice)); // !which is 16 bytes (8 bytes for the pointer and 8 bytes for the length) because a slice is a fat pointer that contains both a pointer to the data and a length field to keep track of how many elements are in the slice.

    let names: [String; 3] = [String::from("Alice"), String::from("Bob"), String::from("Charlie")]; // This line creates an array of 3 String variables, each initialized with a different name

    for name in &names //use refrence to avoid moving the ownership of the String variables in the array
    {
        println!("The name is: {}", name);
    }

    println!("{:?}", names); // This line prints the array of String variables using the debug format, which shows the contents of the array
}

fn flow_control() -> ()
{
    // ! for loop
    for i in 0..=5 { // This is a for loop that iterates from 0 to 5 inclusive //! = is used to include the upper bound in the range, so the loop will iterate from 0 to 5 instead of 0 to 4
        println!("The value of i is: {}", i); // This line prints the value of i in each iteration
    }

    // ! for each loop
    for c in "Hello".chars() { // This is a for loop that iterates over the characters of the string "Hello"
        println!("The character is: {}", c); // This line prints each character in the string
    }

    let mut n: i32 = 10;

    // ! if else
    let big_n = 
        if n < 10 && n > -10
        {
            println!("{} is a small number", n);
            0
        }
        else
        {
            println!("{} is a big number", n);
            1
        };

    println!("The value of big_n is: {}", big_n);

    // ! while loop
    while n > 0
    {
        println!("{} is greater than 0", n);
        n -= 1;
    }

    // ! loop
    loop 
    {
        println!("This is an infinite loop");
        break; // This line breaks the loop after the first iteration, so it will only print the message once
    }

    // ! nested loops with labels
    'outer: loop 
    {
        'inner: loop 
        {
            println!("This is the inner loop");
            break 'inner; // This line breaks the inner loop, which will exit the inner loop and continue with the next iteration of the outer loop
            // break 'outer; // This line breaks the outer loop, which will exit the outer loop and end the program
        }
        println!("This is the outer loop");
        break 'outer; // This line breaks the outer loop, which will exit the outer loop
    }

    //  ! match statement
    let num: i32 = 0;
    match num
    {
        0 => println!("The number is zero"), // This arm matches if num is 0
        1..=10 => println!("The number is between 1 and 10"), // This arm matches if num is between 1 and 10 inclusive
        _ => println!("The number is greater than 10"), // This arm matches any other value of num
    }

    // ! if let expression
    let some_option: Option<i32> = Some(5); // This line creates an Option variable named some_option that contains a value of 5
    //if bsome_option holds a some() value, then true;
    if let Some(value) = some_option // This line uses an if let expression to check if some_option is a Some variant, and if it is, it binds the contained value to the variable value, which can be used within the block of code that follows
    {
        println!("The value is: {}", value); // This line prints the value contained in some_option if it is a Some variant
    }

    // shadowing in if let

    let age: Option<i32> = Some(30); // This line creates an Option variable named age that contains a value of 30
    if let Some(age) = age // This line uses an if let expression to check if age is a Some variant, and if it is, it binds the contained value to the variable age, which can be used within the block of code that follows
    {
        println!("The age is: {}", age); // This line prints the value contained in age if it is a Some variant
    }

}


fn expression() -> ()
{
    let t = { //expressions are blocks of code that evaluate to a value, and they can be used in places where a value is expected, such as in variable assignments, function arguments, or return statements.
        let x = 5;
        let y = 10;
        x + y // This is an expression that calculates the sum of x and y, and returns the result as the value of the block, //!no semicolon is used at the end of the line to indicate that this is an expression and not a statement
    };
    println!("The value of t is: {}", t); 
}




//fn diverging_function() -> !
//{
//    panic!("This function will never return!"); // This is a diverging function that will never return a value, and it will cause the program to panic with the message "This function will never return!"
//    unimplemented!(); // This is another diverging function that will never return a value, and it will cause the program to panic with the message "not yet implemented"
//    todo!(); // This is another diverging function that will never return a value, and it will cause the program to panic with the message "not yet implemented"
//}






fn matching() -> ()
{
    let x = 5; 
    match x 
    {
        0 => println!("x is zero"), // This arm matches if x is 0
        1..=10 => println!("x is between 1 and 10"), // This arm matches if x is between 1 and 10 inclusive
        _ => println!("x is greater than 10"), // This arm matches any other value of x 
    }
}







// ! Box
// box is a smart pointer that allows to store data on the heap rather than the stack 
// use box when you have a type wose size can't be known at compile time 
// returns a pointer to the data stored on the heap

// ! Box vs &
// box allocates data on heap and owns it, also responsible for dellocating when variable goes out of scope
// refrence only points to a value already in memory
// ? 

fn heap() 
{
    let x: i32 = 5;
    let y: Box<i32> = Box::new(x); // This line creates a new Box that contains the value of x, and assigns it to the variable y. 
    // !The Box is a smart pointer that allocates memory on the heap to store the value of x, and it provides ownership and automatic deallocation of that memory when it goes out of scope.
    println!("The value of y is: {}", y);

    // rc is a reference-counted smart pointer that allows multiple owners of the same data, and it keeps track of how many references there are to the data so that it can automatically deallocate the memory when there are no more references. It is used for shared ownership of data, where multiple parts of the code need to access the same data without taking ownership of it.
    // Rc example (shared ownership)

    let s1: Rc<String> = Rc::new(String::from("Hello")); // This line creates a new Rc that contains a String with the value "Hello", and assigns it to the variable s1. The Rc is a reference-counted smart pointer that allows multiple owners of the same data, and it keeps track of how many references there are to the data so that it can automatically deallocate the memory when there are no more references.
    let s2: Rc<String> = Rc::clone(&s1); // This line creates a new Rc that is a clone of s1, which means it points to the same String data as s1, and it increments the reference count of the Rc. The clone method is used to create a new reference to the same data without creating a new copy of the data, which allows for efficient sharing of data between multiple owners.
    println!("The value of s2 is: {}", s2);

    // Weak reference example
    let s3: Rc<String> = Rc::new(String::from("Hello")); // This line creates a new Rc that contains a String with the value "Hello", and assigns it to the variable s3 
    let s4: Weak<String> = Rc::downgrade(&s3); // This line creates a new Weak reference to the same String data as s3, which does not increment the reference count. The downgrade method is used to create a weak reference to the data, which allows for non-owning references that do not affect the lifetime of the data.

    println!("Strong count: {}", Rc::strong_count(&s3));
    println!("Weak count: {}", Rc::weak_count(&s3));

    println!("The value of s4 is: {:?}", s4.upgrade()); // This line attempts to upgrade the weak reference s4 to a strong reference, which will return Some(Rc<String>) if the data is still valid, or None if the data has been deallocated. The upgrade method is used to attempt to access the data through a weak reference, and it returns an Option type that can be unwrapped to get the strong reference if it is still valid.
}

fn mutate (x: &mut i32) -> () // This function takes a mutable reference to an integer variable, and it allows the function to modify the value of the variable that is passed in as an argument. The &mut syntax indicates that the parameter x is a mutable reference, which means that the function can change the value of the integer variable that x points to.
{
    *x += 1; // This line dereferences the mutable reference x and increments the value of the integer variable that x points to by 1. The * operator is used to dereference the mutable reference, which allows us to access and modify the value of the variable that it points to.
}












fn string_vs_str_vs_string_literal () -> ()
{
    // !The main difference between String and &str is that String is an owned type that can be modified
    // !and has a heap-allocated buffer to store its data, while &str is a borrowed type that is immutable
    // !and points to a string slice in memory. String provides more functionality and flexibility for
    // !working with strings, while &str is more lightweight and efficient for read-only string data.

    // !String literals ("hello") are stored directly in the program’s binary and therefore have a static
    // !lifetime ('static). This means they live for the entire duration of the program.

    // !Example of a string literal:
    let s1: &str = "hello"; // points to a string literal stored in the binary
    print!("{}", s1);  
    
    // !A String is dynamically allocated on the heap and can grow or shrink.
    let mut s2: String = String::from("hello");

    // !Because String is owned and mutable, we can modify it:
    s2.push_str(" world");

    // !&str is commonly used to borrow a portion of a string without taking ownership.
    let s3: &str = &s2 [0..5]; // borrowing a slice of the String
    print!("{}", s3);
    

    // !Key differences summary:
    // !1. String → owned, heap allocated, mutable, growable.
    // !2. &str → borrowed string slice, immutable, does not own data.
    // !3. String literal ("text") → a &str stored in the program binary with 'static lifetime.

    // !In practice:
    // !Use String when you need to create or modify strings.
    // !Use &str when you only need to read string data.
}








struct Person { //add mut if you want to make the fields mutable
    name: String,
    age: u32,
    gpa: f32,
}

impl Person
{
    //! method
    fn eat(&self) -> ()
    {
        println!("{} is eating", self.name); // This method takes a reference to the instance of the Person struct (self) and prints a message indicating that the person is eating, using the name field of the struct to personalize the message.
    }
    
    // ! associated function (like a static method in other languages)
    fn new(name: String, age: u32, gpa: f32) -> Person
    {
        Person { name, age, gpa } // This function takes the values for the fields of the Person struct as arguments, creates a new instance of the Person struct with those values, and returns it to the caller. 
        // !The new function is an associated function that is defined within the impl block for the Person struct, and it can be called using the syntax Person::new(...) without needing an instance of the struct.
    }

}


















//tuple structs
struct Point(i32, i32);
struct Color(u8, u8, u8);

#[derive(Debug)]
//unit like structs
struct Unit;

fn struct_example() -> ()
{
    let person1: Person = Person {
        name: String::from("Alice"),
        age: 30,
        gpa: 3.9,
    };
    person1.eat(); // This line calls the eat method on the person1 instance of the Person struct, which will print a message indicating that Alice is eating
    
    println!("Name: {}, Age: {}, GPA: {}", person1.name, person1.age, person1.gpa);
    
    let person2: Person = return_struct_example(String::from("Ahmed"), 25, 3.7);

    println!("Name: {}, Age: {}, GPA: {}", person2.name, person2.age, person2.gpa);

    //copy person1 to person3
    let person3: Person = Person { //ownership of the fields of person1 is moved to person3, and person1 can no longer be used after this point
        ..person1
    };

    println!("Name: {}, Age: {}, GPA: {}", person3.name, person3.age, person3.gpa);

    let name = person3.name; // This line moves the ownership of the name field from person3 to the variable name, and person3 can no longer be used after this point
    // use .clone() if you want to create a copy of the name field instead of moving it
    println!("Name: {}", name);

    // ? using associated function as a constructor
    let person3: Person = Person::new(String::from("Bob"), 25, 3.7); // This line calls the new associated function on the Person struct to create a new instance of the Person struct with the name "Bob", age 25, and gpa 3.7, but it does not assign the new instance to a variable, so it will not be accessible after this line


    let point1 = Point(10, 20); // This line creates a new instance of the Point tuple struct with the values 10 and 20, and assigns it to the variable point1
    println!("Point: ({}, {})", point1.0, point1.1);

    let color1 = Color(255, 0, 0); // This line creates a new instance of the Color tuple struct with the values 255, 0 and 0, and assigns it to the variable color1
    println!("Color: ({}, {}, {})", color1.0, color1.1, color1.2);

    let unit1 = Unit; // This line creates a new instance of the Unit struct, which does not have any fields or associated data, and assigns it to the variable unit1
    println!("{:?}", unit1);
}

fn return_struct_example(name: String, age: u32, gpa: f32) -> Person // !like a constructor function that takes the values for the fields of the Person struct as arguments, creates a new instance of the Person struct with those values, and returns it to the caller. The return type of the function is specified as Person, which indicates that the function will return an instance of the Person struct.
{

    let person1: Person = Person {
        name,
        age,
        gpa,
    };

    person1 // This line returns the person1 struct instance from the function
}














fn enum_example() -> ()
{
    enum Direction {
        North (String),
        South (String),
        East (String),
        West (String),
    }

    let home = Direction::North(String::from("Home")); // This line creates a new instance of the Direction enum with the variant North and a String value of "Home", and assigns it to the variable home

    match home {
        Direction::North(location) => println!("Heading north towards {}", location), // This arm matches if home is a North variant, and it binds the associated String value to the variable location, which can be used within the block of code that follows
        Direction::South(location) => println!("Heading south towards {}", location), // This arm matches if home is a South variant, and it binds the associated String value to the variable location, which can be used within the block of code that follows
        Direction::East(location) => println!("Heading east towards {}", location), // This arm matches if home is an East variant, and it binds
        Direction::West(location) => println!("Heading west towards {}", location), // This arm matches if home is a West variant, and it binds the associated String value to the variable location, which can be used within the block of code that follows   
    }
    
    enum Numbers {
        One,
        Two,
        Three,
    }

    println!("{}", Numbers::One as u8); // This line prints the value of the One variant of the numbers enum, which is 0 by default, but it can be explicitly assigned a different value if needed. The as u8 syntax is used to cast the enum variant to its underlying integer representation, which is an unsigned 8-bit integer in this case.)

    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }
    
    let msg1 = Message::Quit; // This line creates a new instance of the message enum with the variant Quit, which does not have any associated data, and assigns it to the variable msg1
    let msg2 = Message::Move { x: 10, y: 20 }; // This line creates a new instance of the message enum with the variant Move, which has associated data in the form of a struct with fields x and y, and assigns it to the variable msg2
    let msg3 = Message::Write(String::from("Hello")); // This line creates a new instance of the message enum with the variant Write, which has associated data in the form of a String, and assigns it to the variable msg3
    let msg4 = Message::ChangeColor(255, 0, 0); // This line creates a new instance of the message enum with the variant ChangeColor, which has associated data in the form of three integers representing RGB color values, and assigns it to the variable msg4
    
    if let Message::Move { x, y } = msg2 { // This line uses an if let expression to check if the variable msg2 matches the Move variant of the message enum, and if it does, it destructures the associated data into variables x and y, which can be used within the block of code that follows
        println!("Moving to coordinates: ({}, {})", x, y); // This line prints the values of x and y if msg2 is a Move variant
    }











    // !options 
    
    // The Option enum is a powerful tool in Rust for handling cases where a value may be present or absent, and it provides a safe and expressive way to work with optional values without risking null pointer exceptions or other common pitfalls associated with null references in other programming languages.
    enum Option<T> {
        None, // This variant represents the absence of a value, and it does not contain any associated data. The None variant is used to indicate that there is no valid value present, and it allows us to handle cases where a value may be missing or not applicable.
        Some(T), // This variant represents the presence of a value of type T, and it contains the actual value as its associated data. The Some variant is used to indicate that there is a valid value present, and it allows us to access that value when we need it.
    }

    let five = add_one(Some(5)); // some is five
    let six = add_one(five); // some is six
    let none = add_one(None);

}

fn add_one( x: Option<i32>) -> Option<i32> {
    match x {
        Some(i) => Some(i + 1), // This arm matches if x is a Some variant, and it takes the value i contained in the Some variant, adds 1 to it, and returns a new Some variant with the result
        None => None, // This arm matches if x is a None variant, and it simply returns None
    }
}











//concrete types
struct A; // This line defines a new struct named A, which is an empty struct that does not have any fields or associated data. The struct can be used to create instances of A, but it does not contain any information or behavior on its own.
struct _Conc(A); // This line defines a new tuple struct named Conc that contains a single field of type A. The tuple struct allows us to create instances of Conc that contain an instance of A, and it provides a way to group related data together in a simple and concise way. The Conc struct can be used to create instances that hold an instance of A, and it can also be used to implement methods or traits that operate on the contained A value if needed.


// !generics types
struct GenericStruct<T>(T);  //generic struct that can hold a value of any type T. The <T> syntax indicates that this struct is generic and can work with any type, and the field of the struct is of type T, which means it can hold a value of that type when an instance of the struct is created. 

struct _Point2<T, U> // This line defines a new generic struct named Point that has two type parameters, T and U, which can be used to specify the types of the fields of the struct when an instance is created. The Point struct has two fields, x and y, which are of type T and U respectively, which means that they can hold values of those types when an instance of the struct is created.
{
    x: T,
    y: U,
}

fn generic_exmaple2<T>(_s : GenericStruct<T>) -> () // This function takes an instance of the GenericStruct struct that holds a value of type T as a parameter, and it does not return any value. The _s parameter is of type GenericStruct<T>, which means it can accept an instance of the GenericStruct struct that holds a value of type T when the function is called.
{
    // This function does not perform any operations on the input parameter, but it can be modified to do so if needed. The generic nature of the GenericStruct struct allows us to create instances of it with different types, and we can use this function to work with those instances regardless of their specific type.
}

fn generic_function<T>(x: T) -> T { // This is a generic function that takes a parameter of any type T and returns a value of the same type T. The <T> syntax indicates that this function is generic and can work with any type, and the parameter x is of type T, which means it can accept any value of that type when the function is called.
    x // This line simply returns the value of x, which is of type T, without performing any operations on it. The function can be used to return the input value as-is, or it can be modified to perform some operations on the input value before returning it if needed.
}


// !const generics
struct ArrayWrapper<T, const N: usize> { // This line defines a new struct named ArrayWrapper that has a generic type parameter T and a const generic parameter N of type usize. The struct has a single field named data, which is an array of type T with a length of N. The const generic parameter N allows us to specify the length of the array at compile time, which can be useful for creating fixed-size arrays or for enforcing certain constraints on the size of the data being stored in the struct. The ArrayWrapper struct can be used to create instances that hold an array of a specific type and length, and it can also be used to implement methods or traits that operate on the contained array if needed.
    data: [T; N]
}












// ! traits

trait Animal 
{
    fn eat(&self) -> () //can be overridden by the implementing type if needed
    {
        print!("eating"); // This method provides a default implementation for the eat method, which means that any type that implements the Animal trait can use this implementation without needing to provide its own. The eat method takes a reference to self and prints a message indicating that the animal is eating, using the sound method to get the appropriate sound for the specific type of animal that is calling the eat method.
    }
    fn sound(&self) -> String; // This line defines a method signature for the sound method, which takes a reference to self and returns a String. The method does not have a body, which means that it is an abstract method that must be implemented by any type that implements the Animal trait.
}
struct Dog {
    name: String,
}
struct Cat {
    name: String,
}

impl Animal for Dog 
{
    fn sound(&self) -> String { // This line implements the sound method for the Dog struct, which means that any instance of the Dog struct can call the sound method to get the sound that a dog makes. The implementation of the sound method for the Dog struct returns a String that represents the sound of a dog, which is "Woof!" in this case.
        String::from("Woof!")
    }
}

impl Animal for Cat
{
    fn sound(&self) -> String { 
        String::from("Meow!")
    }
}

// !traits as parameters
fn make_sound(animal: &impl Animal) -> String { // This function takes a reference to a type that implements the Animal trait as a parameter, and it returns a String. The &dyn _Animal syntax indicates that the parameter animal is a trait object, which means that it can accept a reference to any type that implements the Animal trait when the function is called. The function can be used to call the sound method on the provided animal reference, which will return the appropriate sound based on the specific type of animal that is passed in as an argument.
    animal.sound() // This line calls the sound method on the provided animal reference, which will return a String that represents the sound made by the specific type of animal that is passed in as an argument. The function can be used to get the sound of any type that implements the Animal trait, which allows for polymorphic behavior and code reuse.
}

// !trait Bounds
fn print_animal_sound<T: Animal>(animal: &T) -> String { // This function takes a reference to a type T that implements the Animal trait as a parameter, and it returns a String. The <T: Animal> syntax indicates that the function is generic and can work with any type T that implements the Animal trait, and the parameter animal is a reference to that type. The function can be used to call the sound method on the provided animal reference, which will return the appropriate sound based on the specific type of animal that is passed in as an argument.
    animal.sound() // This line calls the sound method on the provided animal reference, which will return a String that represents the sound made by the specific type of animal that is passed in as an argument. The function can be used to get the sound of any type that implements the Animal trait, which allows for polymorphic behavior and code reuse.
}

// !return types that implement traits
fn create_dog() -> impl Animal  // This function returns a type that implements the Animal trait, but it does not specify the exact type in the function signature. The impl Animal syntax indicates that the function will return some type that implements the Animal trait, but it does not reveal what that type is to the caller. This allows for flexibility in the implementation of the function, as it can return any type that implements the Animal trait without needing to specify it explicitly in the function signature. The function can be used to create and return an instance of a type that implements the Animal trait, which can then be used to call the sound method and get the appropriate sound based on the specific type of animal that is returned.
{
    Dog { name: String::from("Buddy") } // This line creates a new instance of the Dog struct with the name "Buddy", which implements the Animal trait, and returns it from the function. The returned instance can be used to call the sound method and get the sound of a dog, which is "Woof!" in this case.
}

// !where clauses
fn print_animal_sound_where<T>(animal: &T) -> String // This function takes a reference to a type T as a parameter, and it returns a String. The <T> syntax indicates that the function is generic and can work with any type T, and the parameter animal is a reference to that type. The function can be used to call the sound method on the provided animal reference, but it does not specify any trait bounds on the type T in the function signature.
where
    T: Animal, // This line specifies a trait bound on the type parameter T, which means that T must implement the Animal trait in order for this function to be valid. The where clause allows us to specify trait bounds separately from the function signature, which can make the code more readable and easier to understand when there are multiple trait bounds or when the bounds are complex.
{
    animal.sound() // This line calls the sound method on the provided animal reference, which will return a String that represents the sound made by the specific type of animal that is passed in as an argument. The function can be used to get the sound of any type that implements the Animal trait, which allows for polymorphic behavior and code reuse.
}

fn sum2 <T> (a: T, b: T) -> T
where
    T: std::ops::Add<Output = T>,
{
    a + b
}









// ! Dynamic trait objects
/*
Traits by themselves are abstract, they don’t have a size:
Rust needs to know the size of a type at compile time
But Dog and Cat are different sizes
Solution:
Use dyn Animal → Rust uses pointer + vtable for runtime dispatch
*/

fn return_animal(s: &str) -> Box<dyn Animal> { //dyn stands for “dynamic” and is used to create a trait object: 
    match s {
        "dog" => Box::new(Dog { name: String::from("Doggy") }),
        "cat" => Box::new(Cat { name: String::from("Simba") }),
        _ => panic!(),
    }
}


// !static dispatch
// means that the function/method to call is decided at compile time, not at runtime.
// When you call a function, the compiler already knows exactly which function implementation will run, so it can: Inline it, Optimize it, Avoid any runtime overhead



//!dynamic dispatch 
// instead of the compiler knowing the exact type, it only knows: “This thing implements a trait… I’ll figure out the exact function later.”
// Dynamic dispatch happens when you use trait objects (dyn Trait) => &dyn or box<dyn __>.
// Rust uses something called a vtable (virtual table): The variable (animal) stores: A pointer to the data, A pointer to a table of function implementations (vtable)
// At runtime: Looks up the correct function in the vtable, Calls it












// ! PartialEq && PartialOrd
#[derive(PartialEq, PartialOrd)]
struct MyStruct 
{
    value: i32,
}
fn compare_structs(s1: &MyStruct, s2: &MyStruct) -> () // This function takes two references to MyStruct instances as parameters, and it does not return any value. The function can be used to compare the two MyStruct instances using the derived PartialEq and PartialOrd traits, which allow us to check for equality and order between the instances based on their value field.
{
    if s1 == s2 { // This line checks if the two MyStruct instances are equal using the PartialEq trait, which compares the value fields of the instances for equality
        println!("The structs are equal");
    } else if s1 < s2 { // This line checks if s1 is less than s2 using the PartialOrd trait, which compares the value fields of the instances for ordering
        println!("s1 is less than s2");
    } else {
        println!("s1 is greater than s2");
    }
}


// ! ops
use std::ops;
fn multiply<T: ops::Mul<Output = T>>(a: T, b: T) -> T // This is a generic function named multiply that takes two parameters of type T, where T is a type that implements the Mul trait with an output type of T. The function returns a value of type T, which is the result of multiplying the two input parameters together using the * operator. The trait bound T: ops::Mul<Output = T> ensures that the function can only be called with types that support multiplication and return a value of the same type when multiplied together.
{
    a * b
}

// !ops::Add
struct Foo;
struct Bar;

struct FooBar;

impl ops::Add<Bar> for Foo // This line implements the Add trait for the Foo struct, where the right-hand side of the addition is of type Bar. This means that we can use the + operator to add an instance of Foo to an instance of Bar, and it will return a new instance of Foo as the result.
{
    type Output = FooBar; // This line specifies the associated type Output for the Add trait implementation, which indicates that the result of adding a Foo and a Bar will be of type FooBar. The Output type is used to define the return type of the addition operation when we use the + operator with instances of Foo and Bar.
    fn add(self, _rhs: Bar) -> FooBar { // This line defines the implementation of the add method for the Add trait, which takes ownership of self (the instance of Foo) and takes a parameter _rhs of type Bar. The method returns a new instance of FooBar as the result of the addition operation.
        FooBar // This line simply returns a new instance of FooBar, which is the result of adding a Foo and a Bar together. The actual logic for how the addition is performed can be implemented within this method if needed, but in this case, it simply returns a new instance of FooBar without any specific behavior.
    }
}





fn main() -> ()
{
    print_greeting("world");
    data_types_example();
    integer_example();
    string_example();
    tuple_example();
    array_example();
    flow_control();
    expression();
    //diverging_function();
    matching();
    heap();
    string_vs_str_vs_string_literal();
    struct_example();
    enum_example();

    generic_function(12);
    generic_exmaple2(GenericStruct(67));

    // !const generics example
    let _array: [ArrayWrapper<i32, 5>; 3] = [ // This line creates an array of three ArrayWrapper instances, where each ArrayWrapper holds an array of five i32 values. The type of the array is specified as [ArrayWrapper<i32, 5>; 3], which indicates that it is an array of three elements, where each element is an instance of the ArrayWrapper struct with a generic type parameter of i32 and a const generic parameter of 5.
        ArrayWrapper { data: [1, 2, 3, 4, 5] }, // This line creates the first instance of the ArrayWrapper struct with an array of five i32 values (1, 2, 3, 4, 5) and assigns it to the first element of the array.
        ArrayWrapper { data: [6, 7, 8, 9, 10] }, // This line creates the second instance of the ArrayWrapper struct with an array of five i32 values (6, 7, 8, 9, 10) and assigns it to the second element of the array.
        ArrayWrapper { data: [11, 12, 13, 14, 15] }, // This line creates the third instance of the ArrayWrapper struct with an array of five i32 values (11, 12, 13, 14, 15) and assigns it to the third element of the array.
    ];


    let mut x = 5; // !only 1 mutable variable can exist in a scope, and it cannot be accessed while it is being mutated, which helps prevent
    // in contrasst non-mutable variables can be accessed by multiple parts of the code at the same time,
    mutate(&mut x);
    println!("The value of x is: {}", x);

    // !first rule of borrowing: At any given time, you can have either one mutable reference or any number of immutable references, but not both. This rule ensures that there are no data races.
    // !second rule of borrowing: References must always be valid. This means that you cannot have a reference to data that has been deallocated or moved, which helps prevent dangling references and use-after-free errors.
    // !third rule of borrowing: refrences cant outlive the data they refer to, which means that a reference cannot be used after the data it points to has been deallocated, which helps prevent dangling references and use-after-free errors.

    // ? macros
    // is_assert!() is a macro in Rust that is used to check if a condition is true, and if it is not, it will panic with a message that includes the values of the expressions being compared. The assert! macro is commonly used in testing to verify that certain conditions hold true, and it can also be used in regular code to enforce invariants or check for errors.
    // assert!() is a macro that takes a boolean expression as an argument, and it checks if the expression evaluates to true. If the expression is false, the assert! macro will panic and print a message that includes the file name, line number, and the values of the expressions being compared.
    // matches!() is a macro in Rust that is used to check if a value matches a certain pattern, and it returns a boolean value indicating whether the match was successful or not. The matches! macro is often used in conjunction with pattern matching to simplify code and make it more concise. 
    
    //we use | or @ or .. to match multiple patterns in a single arm of a match statement, which can help reduce code duplication and make the code more readable. The | operator is used to match multiple patterns that are alternatives, while the @ operator is used to bind a value to a variable while also matching it against a pattern, and the .. syntax is used to ignore certain values in a pattern match.

    sum(5, 10);
    sum(3.5, 4.5);
}






// sum example
fn sum<T: std::ops::Add<Output = T>>(a: T, b: T) -> T // This is a generic function named sum that takes two parameters of type T, where T is a type that implements the Add trait with an output type of T. The function returns a value of type T, which is the result of adding the two input parameters together using the + operator. The trait bound T: std::ops::Add<Output = T> ensures that the function can only be called with types that support addition and return a value of the same type when added together. 
{
    a + b
}