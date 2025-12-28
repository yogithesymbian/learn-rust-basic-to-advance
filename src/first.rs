use crate::third::yo_hello as yo_hello_third;
pub fn yo_hello(){
    println!("yo hello!");

    yo_hello_third();
}

pub mod second {
    pub mod third {
        pub fn yo_hello(){
            // bisa kaya gini
            // crate::first::yo_hello();

            // atau gini
            super::super::yo_hello();
        }
    }
}