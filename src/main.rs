mod first;
mod second;
mod third;
mod model;

use first::yo_hello;
use second::yo_hello as yo_hello_second;

#[test]
fn test_use(){
    // without use
    // first::yo_hello();
    // second::yo_hello();

    yo_hello();
    yo_hello_second();
    first::second::third::yo_hello();
}

use model::User;
#[test]
fn test_module(){
    let user = User {
        first_name: String::from("Yogi"),
        last_name: String::from("Widodo"),
        username: String::from("yogithesymbian"),
        email: String::from("yogiarifwidodo@icloud.com"),
        age: 20,
    };
    println!("Hello, {}!", user.first_name);
    user.say_hello("Arif");
}

fn main() {
    let user = model::User {
        first_name: String::from("Yogii"),
        last_name: String::from("Widodo"),
        username: String::from("yogithesymbian"),
        email: String::from("yogiarifwidodo@icloud.com"),
        age: 20,
    };
    println!("Hello, {}!", user.first_name);
    user.say_hello("Arif");
}

#[test]
fn hello_test() {
    println!("Hello Test");
}

#[test]
fn test_variable(){
    let name = "Yogi Arif Widodo";
    println!("hello {}", name);
}

#[test]
fn test_mutable(){
    let mut name = "Yogi Arif Widodo";
    println!("hello {}", name);
    name = "President Yogi";
    println!("hello {}", name);
}

#[test]
fn test_static_typing(){
    // let mut name = "Yogi Arif Widodo";
    // println!("hello {}", name);

    // name = 10;
}

#[test]
fn shadowing(){
    let name = "Yogi Arif Widodo";
    println!("hello {}", name);

    let name = 10;
    println!("hello {}", name);
}

/*
lorem comment
hello brother
 */
#[test]
fn test_comment(){
    println!("hello world comment");
}

/*
Data Type
Scalar & Compound Type
 */

#[test]
fn test_explicit(){
    let age: i32 = 20;
    println!("hello {}", age);
}

/*
i8 length:
 */
#[test]
fn test_number(){
    let a: i8 = 10;
    println!("hello {}", a);

    let b: f32 = 10.5;
    println!("hello {}", b);
}

#[test]
fn test_number_conversion(){
    let a: i8 = 10;
    println!("hello {}", a);

    let b: i16 = a as i16;
    println!("hello {}", b);

    let c: i32 = a as i32;
    println!("hello {}", c);

    let d: i64 = 1000000000;
    let e: i8 = d as i8; // overflow integer
    println!("hello {}", e);
}

#[test]
fn test_numeric_operation(){
    let a = 10;
    let b = 10;
    let c = a * b;
    println!("hello {}", c);
    let d = a / b;
    println!("hello {}", d);
    let e = a + b;
    println!("hello {}", e);
}

// Augmented Assignment
#[test]
fn test_augmented(){
    let mut a = 10;
    println!("hello {}", a);

    a += 10;
    println!("hello {}", a);

    a -= 10;
    println!("hello {}", a);
}

// Boolean
#[test]
fn test_bully_an(){
    let a = true;
    let b: bool = false;
    println!("hello {} {}", a, b);
}

// Comparison Operators
#[test]
fn test_bully_cond(){
    let result = 10 > 20;
    println!("hello {}", result);
}

#[test]
fn test_bully_operation(){
    let absen = 75;
    let nilai_akhir = 80;

    let lulus_absen = absen >= 75;
    let lulus_nilai_akhir = nilai_akhir >= 75;

    let lulus = lulus_absen && lulus_nilai_akhir;
    println!("hello {}", lulus);
}

#[test]
fn test_char(){
    let char1 = 'a';
    let char2 = 'b';
    println!("hello {}", char1);
    println!("hello {}", char2);
}

#[test]
fn test_tuple(){
    let data: (i32, f64, u8) = (500, 6.4, 1);
    println!("hello {}", data.1);
    println!("hello {:?}", data);

    let a = data.0;
    println!("hello {}", a);
}

#[test]
fn test_destructuring(){
    let data: (i32, f64, u8) = (500, 6.4, 1);
    println!("hello {:?}", data);

    let (x, y, _) = data;
    println!("{} {} ", x, y);
}

#[test]
fn test_mut_destructuring(){
    let mut data: (i32, f64, u8) = (500, 6.4, 1);
    println!("hello {:?}", data);

    let (x, y, _) = data;
    println!("{} {} ", x, y);
    data.0 += 10;
    data.1 += 2.3;
    println!("hello {:?}", data);
}

/*
Tuple Empty
 */
fn unit(){
    println!("hello unit");
}
#[test]
fn test_tuple_unit(){
    let result = unit();
    println!("{:?}", result);

    let test = ();
    println!("{:?}", test);
}

#[test]
fn test_array(){
    let array = [1, 2, 3, 4, 5];
    println!("hello {:?}", array);
    println!("hello {}", array[0]);

    let b: [i32; 2] = [3, 5];
    println!("hello {:?}", b);
}

#[test]
fn test_mut_array(){
    let mut array = [1, 2, 3, 4, 5];
    println!("hello {:?}", array);
    println!("hello {}", array[0]);
    array[0] += 10;
    println!("hello {}", array[0]);

    let length = array.len();
    println!("hello {:?}", length);
}

#[test]
fn test_two_dimensional_array(){
    let matrix: [[i32; 3]; 2] = [[1, 2, 9], [3, 4, 7]];
    println!("hello {:?}", matrix);
    println!("hello {:?}", matrix[0]);
    println!("hello {:?}", matrix[1][0]);
}

const MAXIMUM_NUMBER: i32 = 10000;

#[test]
fn test_constant(){
    const MINIMUM_NUMBER: i32 = 100;
    println!("constant {} {}", MINIMUM_NUMBER, MAXIMUM_NUMBER);
}

/*
Variable Scope
 */

#[test]
fn test_variable_scope(){
    let yogi = 1;
    { // inner power ranger merah scope
        println!("yogi: {}", yogi);
        let arif = 2;
        println!("arif: {}", arif);
    }
    // println!("inner arif: {}", arif); // error
}

/*
Memory Management
Garbage Collection
 */

#[test]
fn stack_heap(){
    function_a();
    function_b();
}

fn function_a(){
    let a = 10;
    let b = String::from("Yogi");
    println!("hello {} {}", a, b);
}
fn function_b(){
    let a = 10;
    let b = String::from("Arif");
    println!("{} {}", a, b);
}

/*
Drop Function
Stack & Heap
Immutable Str
 */

#[test]
fn test_string(){
    let name: &str = "  Yogi Arif Widodo.     ";
    let trim: &str = name.trim();
    println!("hello {}", name);
    println!("hello {}", trim);
}

#[test]
fn string_type(){
    // let name: String = String::from("Yogi Arif");
    // name.push_str("Widodo"); // error
    let mut name: String = String::from("Yogi Arif");
    name.push_str(" Widodo");
    println!("hello {}", name);

    let john = name.replace("Yogi", "Yoggii");
    println!("hello {}", john);
}

#[test]
fn test_ownership_rules(){
    let a = 10;
    {
        let b = 20;
        println!("hello {}", b);
    }
    println!("hello {}", a);
    // println!("hello {}", b);
}

// Data Copy
#[test]
fn test_data_copy(){
    let a = 10;
    let mut b = a;
    b += 10;
    println!("hello {} {}", a, b);
}

// Ownership Movement
#[test]
fn test_ownership_movement(){
    let name1 = String::from("Yogi Arif Widodo");
    println!("name1 {}", name1);
    let name2 = name1; // value moved here
    // println!("name {} {}", name1, name2);
    // println!("name1 {}", name1);

    println!("hello {}", name2);
}

#[test]
fn test_clone(){
    let name1 = String::from("Yogi Arif Widodo");
    let name2 = name1.clone();
    println!("name2 {}", name2);
}

#[test]
fn test_if_expression(){
    let value = 7;
    let result: &str;

    if value >= 8 {
        result = "Greater";
    } else if value >= 6 {
        result = "Less";
    } else if value >= 3 {
        result = "Equal";
    } else {
        result = "Bad";
    }
    println!("result {}", result);

    let result = if value >= 8 {
        "Good"
    } else if value >= 6 {
        "Not Bad"
    } else if value >= 3 {
        "Bad"
    } else {
        "Very Bad"
    };
    println!("result {}", result);
}

#[test]
fn loop_expression(){
    let mut counter = 0;
    loop {
        counter += 1;
        if counter > 10 {
            break;
        } else if counter % 2 == 0 {
            continue;
        }
        println!("loop counter {}", counter);
    }
}

#[test]
fn test_loop_return_value(){
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter > 10 {
            break counter * 2;
        }
    };
    println!("loop counter {}", result);
}

#[test]
fn loop_label(){
    let mut number = 1;
    'outer: loop {
        let mut i = 1;
        loop {
            if number > 10 {
                break 'outer;
            }

            println!("loop number {} x {} = {}", number, i, number * i);

            i += 1;
            if i > 10 {
                break;
            }
        }
        number += 1;
    }
}

#[test]
fn while_loop(){
    let mut number = 0;
    while number <= 10 {
        if number % 2 == 0 {
            println!("Counter : {}", number);
        }
        number += 1;
    }
}

#[test]
fn array_iteration(){
    let array: [&str; 5] = ["A", "B", "C", "D", "E"];
    let mut index = 0;

    while index < array.len(){
        println!("[while] Value {}", array[index]);
        index += 1;
    }

    for value in array {
        println!("[for] Value {}", value);
    }

    let range = 0..5;
    println!("[] Range {:?}", range.start);
    println!("[] Range {:?}", range.end);

    for value in range {
        println!("[range] Value {}", value);
    }

    let range = 0..=5;
    println!("[] Range {:?}", range.start());
    println!("[] Range {:?}", range.end());

    for value in range {
        println!("[range inclusive] Value {}", value);
    }
}

#[test]
fn test_say(){
    let first_name = "Yogi";
    let last_name = "Widodo";
    say_hello(first_name, last_name);
    say_hello("Lord", "Martial");
    say_hello("first_name", "last_name");
}

fn say_hello(first_name: &str, last_name: &str) {
    println!("Goodbye {} {}", first_name, last_name);
}

fn factorial_loop(n: i32) -> i32{
    if n < 1 {
        return 0;
    }

    let mut result = 1;
    for i in 1..=n {
        result *= i;
    }
    return result;
}
#[test]
fn test_return_value(){
    let result = factorial_loop(5);
    println!("Result : {}", result);

    let result = factorial_loop(-10);
    println!("Result : {}", result);
}

fn print_text(value: String, times: u32){
    if times == 0 {
        return;
    } else {
        println!("{}", value);
    }
    print_text(value, times - 1);
}

#[test]
fn test_print_text(){
    print_text(String::from("Hello World!"), 50);
}

fn factorial_recursive(n: u32) -> u32{
    if n <= 1 {
        return 1;
    }

    n * factorial_recursive(n - 1)
}

#[test]
fn test_factorial_recursive(){
    let result = factorial_recursive(5);
    println!("Result : {}", result);
}

// Ownership Function
fn print_number(number: i32){
    println!("number {}", number);
}

fn print_hi(name: String){
    println!("name {}", name);
}

#[test]
fn test_print_yogi(){
    let number = 10;
    print_number(number); // print_number(10) // copy
    println!("still works number {}", number); // still works

    let name = String::from("Yogi");
    print_hi(name);
    // println!("borrowed name {}", name);
}

// return value
fn full_name(first_name: String, last_name: String) -> (String, String, String){
    let full_name = format!("{} {}", first_name, last_name);
    (first_name, last_name, full_name)
}

// Dangling Pointer -> &String // -> String
fn full_name_reference(first_name: &String, last_name: &String) -> String {
    format!("{} {}", first_name, last_name)
}

#[test]
fn test_full_name(){
    let first_name = String::from("Yogi");
    let last_name = String::from("Widodo");
    let _full_name = full_name_reference(&first_name, &last_name);
    println!("full_name: {}", _full_name);
    println!("first_name: {}", first_name);
    let (_, _, full_name) = full_name(first_name, last_name);
    println!("full_name: {}", full_name);
    // println!("first_name: {}", first_name);
}

// Borrowing / Reference cant change data except Mutable Reference
fn change_value(_value: &String){
    // Cannot borrow immutable local variable `value` as mutable
    // value.push_str("Test");
}

#[test]
fn test_change_value(){
    let mut value = String::from("Test");
    change_value(&value);
    value.push_str("Test");
    println!("value: {}", value);
}

// Borrowing / Reference cant change data except Mutable Reference
fn change_value_mut(value: &mut String){
    // Cannot borrow immutable local variable `value` as mutable
    value.push_str("Test");
}

#[test]
fn test_change_value_mut(){
    // let mut value = String::from("Arif");

    // except
    // let valueBorrow1 = &value;
    // let valueBorrow2 = &value;

    // let valueBorrow1 = &mut value;
    // let valueBorrow2 = &mut value;
    //
    // change_value_mut(valueBorrow1);
    // change_value_mut(valueBorrow2);
    //
    // println!("value: {}", value);

    let mut value = String::from("Arif");

    // except
    let value_borrow = &mut value;
    change_value_mut(value_borrow);
    change_value_mut(value_borrow);
    change_value_mut(value_borrow);
    println!("value: {}", value);
}

// Dangling Pointer

// Slice is reference
#[test]
fn test_slice(){
    let array: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let slice: &[i32] = &array[..];
    println!("slice: {:?}", slice);

    let slice2 = &array[0..5];
    println!("slice2: {:?}", slice2);

    let slice3 = &array[5..];
    println!("slice3: {:?}", slice3);
}

struct Person {
    first_name: String,
    middle_name: String,
    last_name: String,
    age: u8
}

#[test]
fn test_person(){
    let first_name = String::from("Yogi");
    let person: Person = Person {
        first_name,
        middle_name: String::from("Arif"),
        last_name: String::from("Widodo"),
        age: 26,
    };
    person.say_hello("Budi");
    // println!("first_name: {}", first_name); // borrowed
    // println!("middle_name: {}", middle_name); // borrowed

    print_person(&person);

    let person2: Person = Person {
        last_name: person.last_name.clone(),
        ..person
    };
    print_person(&person2);
    println!("{}", person.last_name); // no borrowing

    // match
    match person2 {
        Person { first_name, middle_name, .. } => {
            println!("first_name: {}, middle_name: {}", first_name, middle_name);
        }
    }
}

fn print_person(person: &Person) {
    println!("{}", person.first_name);
    println!("{}", person.middle_name);
    println!("{}", person.last_name);
    println!("{}", person.age);
}

struct GeoPoint (f64, f64);

#[test]
fn test_geo_point(){
    let geo_point: GeoPoint = GeoPoint(-123123.123, 123.123123);
    println!("{}", geo_point.0);
    println!("{}", geo_point.1);
}

struct NothingJob;
#[test]
fn test_job(){
    let _nothing1 = NothingJob;
    let _nothing2 = NothingJob;
}


// Methods
impl Person {
    fn say_hello(&self, name: &str){
        println!("Hello, {}! my name is {}", self.first_name, name);
    }
}

impl GeoPoint {
    fn new(long: f64, lat: f64) -> GeoPoint {
        GeoPoint(long, lat)
    }
}

#[test]
fn test_associated_fn(){
    let geo_point = GeoPoint::new(-123.123, -123.123);
    println!("{}", geo_point.0);
}

enum Level {
    Regular,
    Premium,
    Platinum
}

#[test]
fn test_level(){
    let _level1 = Level::Regular;
    let _level2 = Level::Premium;
    let _level3 = Level::Platinum;

    // Pattern Matching Enum
    match _level1 {
        Level::Regular => {
            println!("Regular");
        }
        Level::Premium => {
            println!("Premium");
        }
        Level::Platinum => {
            println!("Platinum");
        }
    }
}

// Enum Data
enum Payment {
    CreditCard(String),
    BankTransfer(String, String),
    EWallet(String, String),
}

#[test]
fn test_payment(){
    let _payment = Payment::CreditCard(String::from("9999991238912"));
    _payment.pay(50000000);
    let _payment = Payment::BankTransfer(String::from("BCA"), String::from("89127381923"));
    _payment.pay(100000000);
    let _payment = Payment::EWallet(String::from("John"), String::from("Mary"));
    _payment.pay(999999);
}

impl Payment {
    fn pay(&self, amount: u32){
        // Destructing Enum Data Pattern
        match self {
            Payment::CreditCard(number) => {
                println!("Paying with credit card {} amount {}", number, amount);
            }
            Payment::BankTransfer(bank, number) => {
                println!("Paying with bank transfer {} amount {}", bank, amount);
            }
            Payment::EWallet(wallet, number) => {
                println!("Paying with Wallet {} amount {}", wallet, amount);
            }
        }
    }
}

// Access Data Enum | Pattern Matching
#[test]
fn test_pattern_matching_value(){
    let name = "Arif";
    match name {
        "Yogi" | "Arif" => {
            println!("Yogi");
        },
        other => {
            println!("other: {}", other);
        }
    }

    // Range Pattern
    let value = 50;
    match value {
        75..=100 => {
            println!("Great: {}", value);
        },
        50..=74 => {
            println!("Good: {}", value);
        }
        25..50 => {
            println!("Rest: {}", value);
        }
        _ => {
            println!("Ignoring");
        }
    }

    // match expression
    let value: i32 = 2;
    let result: &str = match value {
        0 => "nol",
        1 => "satu",
        _ => "invalid"
    };
    println!("result: {}", result);
}

#[test]
fn test_struct_pattern() {
    let point = GeoPoint::new(2.0,0.0);
    match point {
        GeoPoint(longitude, _) => {
            println!("longitude: {}", longitude);
        }
        // GeoPoint(0.0, latitude) => {
        //     println!("latitude: {}", latitude);
        // }
        // GeoPoint(longitude, latitude) => {
        //     println!("longitude: {}, latitude: {}", longitude, latitude);
        // }
    }
}


// Type ALias
type Age = u8;
type IdentityNumber = String;

struct Customer {
    id: IdentityNumber,
    name: String,
    age: Age
}

type Pelanggan = Customer;

#[test]
fn test_customer(){
    let customer = Customer {
        id: String::from("1234"),
        name: String::from("Yogi"),
        age: 26
    };
    println!("{}", customer.name);
}


// Trait
trait CanSayYogi {
    fn yogi(&self) -> String {
        String::from("Yogiiiii")
    }
    fn say_yogi(&self) -> String;
    fn say_yogi_to(&self, name: &str) -> String;
}

trait CanSayGoodBye {
    fn good_bye(&self) -> String;
    fn good_bye_to(&self, name: &str) -> String;
}

impl CanSayYogi for Person {
    fn say_yogi(&self) -> String {
        format!("Hello, my name is {}", self.first_name)
    }
    fn say_yogi_to(&self, name: &str) -> String {
        format!("Hello, {}!, my name is {}", name, self.first_name)
    }
}

impl CanSayGoodBye for Person {
    fn good_bye(&self) -> String {
        format!("Goodbye, my name is {}", self.first_name)
    }
    fn good_bye_to(&self, name: &str) -> String {
        format!("Goodbye, {}! my name is {}", name, self.first_name)
    }
}

fn say_yogi_trait(value: &impl CanSayYogi) {
    println!("{}", value.say_yogi());
}

fn say_good_bye_trait(value: &(impl CanSayYogi + CanSayGoodBye)){
    println!("{}", value.say_yogi());
    println!("{}", value.good_bye_to("Arif"));
}

#[test]
fn test_trait(){
    let person = Person {
        first_name: String::from("Yogi"),
        middle_name: String::from("Arif"),
        last_name: String::from("Widodo"),
        age: 26,
    };
    say_yogi_trait(&person);
    let result = person.yogi();
    println!("{}", result);
    println!("{}", person.say_yogi());
    println!("{}", person.say_yogi_to("Arif"));

    println!("{}", person.good_bye());
    println!("{}", person.good_bye_to("Arif"));

    println!("----");
    say_good_bye_trait(&person);

    CanSayYogi::say_yogi(&person);
    Person::say_yogi(&person);
}


struct SimplePerson {
    name: String,
}

impl CanSayGoodBye for SimplePerson {
    fn good_bye(&self) -> String {
        format!("Goodbye, my name is {}", self.name)
    }

    fn good_bye_to(&self, name: &str) -> String {
        format!("Goodbye, {}! my name is {}", name, self.name)
    }
}

// Return Trait
fn create_person(name: String) -> impl CanSayGoodBye {
    SimplePerson { name }
}

#[test]
fn test_return_trait(){
    let person = create_person(String::from("Yogi"));
    println!("{}", person.good_bye());
    println!("{}", person.good_bye_to("Arif"));
}

// Super Trait
trait CanSay: CanSayYogi + CanSayGoodBye{
    fn say(&self) {
        println!("{}", self.say_yogi());
        println!("{}", self.good_bye());
    }
}

struct SimpleMan {
    name: String,
}

impl CanSayYogi for SimpleMan {
    fn say_yogi(&self) -> String {
        todo!()
    }

    fn say_yogi_to(&self, name: &str) -> String {
        todo!()
    }
}

impl CanSayGoodBye for SimpleMan {
    fn good_bye(&self) -> String {
        todo!()
    }

    fn good_bye_to(&self, name: &str) -> String {
        todo!()
    }
}

impl CanSay for SimpleMan {
    fn say(&self) {
        todo!()
    }
}

// Generic
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn get_x(&self) -> &T {
        &self.x
    }

    fn get_y(&self) -> &T {
        &self.y
    }
}

#[test]
fn test_generic_struct(){
    let integer:Point<i32> = Point::<i32> {
        x: 1,
        y: 1
    };

    let float:Point<f64> = Point::<f64> {
        x: 1.0,
        y: 1.0
    };
    println!("{} integer", integer.x);
    println!("{} float", float.x)
}

// Generic Enum
enum Value<T> {
    NONE,
    VALUE(T)
}

#[test]
fn test_generic_enum() {
    let value: Value<i32> = Value::<i32>::VALUE(10);

    match value {
        Value::NONE => println!("NONE"),
        Value::VALUE(value) => println!("VALUE {}", value)
    }
}

// Generic Type Bound
struct Hi<T = SimplePerson> where T: CanSayGoodBye {
    value: T
}

#[test]
fn test_generic_type_bound(){
    let hi = Hi::<SimplePerson> {
        value: SimplePerson {
            name: String::from("Yogi")
        }
    };
    println!("{}", hi.value.good_bye());
}

// Generic Function
fn min<T: PartialOrd>(value1: T, value2: T) -> T {
    if value1 < value2 {
        value1
    } else {
        value2
    }
}

#[test]
fn test_generic_function(){
    println!("{}", min::<i32>(10, 20));
}

#[test]
fn test_generic_method() {
    let point = Point::<i32> {
        x: 10,
        y: 20
    };

    println!("{} {}", point.get_x(), point.get_y());
}

// Generic Trait
trait GetValue<T> where T: PartialOrd {
    fn get_value(&self) -> &T;
}

impl<T: PartialOrd> GetValue<T> for Point<T> where T: PartialOrd{
    fn get_value(&self) -> &T {
        &self.x
    }
}

// Overloadable Operator
use core::ops::Add;
struct Apple {
    quantity: i32
}

impl Add for Apple {
    type Output = Apple;
    fn add(self, rhs: Self) -> Self::Output {
        Apple {
            quantity: self.quantity + rhs.quantity
        }
    }
}

#[test]
fn test_operator_add() {
    let apple1 = Apple {
        quantity: 10
    };
    let apple2 = Apple {
        quantity: 20
    };

    let result = apple1 + apple2;
    println!("result: {}", result.quantity);
}

// Optional Values
fn double(value: Option<i32>) -> Option<i32> {
    match value {
        None => None,
        Some(i) => Some(i * 2)
    }
}

#[test]
fn test_option() {
    let result = double(Some(10));
    println!("result: {:?}", result);

    let result = double(Option::None);
    println!("result: {:?}", result);
}

// Comparing
impl PartialEq for Apple {
    fn eq(&self, other: &Self) -> bool {
        self.quantity == other.quantity
    }
}

use core::cmp::Ordering;


impl PartialOrd for Apple {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.quantity.cmp(&other.quantity))
    }
}

#[test]
fn test_comparing() {
    let apple1 = Apple { quantity: 10 };
    let apple2 = Apple { quantity: 20 };
    println!("apple1 == apple2: {}", apple1 == apple2);
    println!("apple1 > apple2: {}", apple1 > apple2);
    println!("apple1 < apple2: {}", apple1 < apple2);
}

// String Manipulation
#[test]
fn test_string_manipulation() {
    let s = String::from("Yogi Arif Widodo");

    println!("{}", s.to_uppercase());
    println!("{}", s.to_lowercase());
    println!("{}", s.len());
    println!("{}", s.replace("Widodo", "Widodo Arif"));
    println!("{}", s.contains("Arif"));
    println!("{}", s.starts_with("Yogi"));
    println!("{}", s.ends_with("Widodo"));
    println!("{}", s.trim());
    println!("{}", &s[0..3]);
    println!("{:?}", s.get(0..3));
}

struct Category {
    id: String,
    name: String
}
use std::fmt::{Debug, Formatter};

impl Debug for Category {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Category")
            .field("id", &self.id)
            .field("name", &self.name)
            // .field("author", &"Yogi")
            .finish()
    }
}

#[test]
fn test_format() {
    let category = Category {
        id: String::from("1"),
        name: String::from("Food")
    };
    println!("{:?}", category);
}

// Closure
#[test]
fn test_closure() {
    let add_one = |x| x + 1;
    println!("{}", add_one(10));

    let sum = |value1: i32, value2: i32 | -> i32 {
        value1 + value2
    };
    let result = sum(10, 20);
    println!("result: {}", result);
}

// closures as paramters
fn print_with_filter(value: String, filter: fn(String) -> String) {
    let result = filter(value);
    println!("{}", result);
}

#[test]
fn test_closure_as_parameter() {
    let name = String::from("Yogi Arif Widodo");
    let filter = |value: String| -> String {
        value.to_uppercase()
    };
    print_with_filter(name, filter);
}

fn to_uppercase(value: String) -> String {
    value.to_uppercase()
}

#[test]
fn test_function_as_closure() {
    print_with_filter(String::from("Yogi Arif Widodo"), to_uppercase);
}

// not recommended
#[test]
fn test_closure_scope() {
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        println!("counter: {}", counter);
    };
    increment();
    increment();
    increment();

    println!("counter: {}", counter);
}

struct Counter {
    counter: i32
}

impl Counter {
    fn increment(&mut self) {
        self.counter += 1;
        println!("Counter")
    }
}

#[test]
fn test_counter() {
    let mut counter = Counter { counter: 0 };
    counter.increment();
    counter.increment();
    counter.increment();

    println!("counter: {}", counter.counter);
}

// Collection | Heap
/*
Sequences : have index similar array
                = Vector (Vec) | Stack | Last in First Out
                = VecDeque | Can Stack | Can !Stack | Queue
                = LinkedList
Maps : key-value
Sets : Unique without index
 */

#[test]
fn test_vector() {
    let array = ["Yogi", "Arif", "Widodo"];
    for value in array {
        println!("{}", value);
    }
    println!("{:?}", array);
    let mut names: Vec<String> = Vec::<String>::new();
    names.push(String::from("Yogi"));
    names.push(String::from("Arif"));
    names.push(String::from("Widodo"));

    for name in &names { // Ownership sent
        println!("{}", name);
    }

    println!("{:?}", names);
}

