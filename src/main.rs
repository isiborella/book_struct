
#[derive(Debug)]
// #[warn(dead_code)]
struct Book{
    title: String,
    author: String,
    year: u32,
    available: bool,
}

fn main() {

    let mut book_1 = Book::new(String::from("The Alchemist"), String::from("Paulo Coelho"), 1988, true);
    book_1.borrow();

    let mut book_2 = Book::new(String::from("The Alchemist"), String::from("Paulo Coelho"), 1988, false);
    book_2.borrow();
    book_2._return();
}

impl Book {
    fn new (
        title: String,
        author: String,
        year: u32,
        available: bool,
    ) -> Self {
        Self{
            title,
            author,
            year,
            available,
        }
    }

    fn borrow(&mut self){
        if self.available == true {
            println!("Book is available for borrow");
            self.available = false;
        } else {
            println!("Book cannot be borrowed");
        }
    }

    fn _return(&mut self) {
        if self.available == false {
            println!("Book is available for return");
            self.available = true;
        } else {
            println!("Book cannot be returned because it is available");
        }
    }
}