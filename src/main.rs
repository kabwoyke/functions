fn main() {
    my_func();
    with_parameters("James", 23);
    let ans = {
        let x = 2;
        x+1
    };
    println!("from scope {}" , ans);

    let result = add(2, 3);

    println!("Result is {}" , result);
}

fn my_func(){
    println!("Hello From my_func");
}

fn with_parameters(name:&str , age:i32){

    println!("Your name is {} and your age is {}" , name , age);
}

fn add(a:i32 , b:i32) -> i32 {
    a+b
}