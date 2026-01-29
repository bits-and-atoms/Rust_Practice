struct Parrot;
struct Sparrow;
struct Dog;

trait Movement {
    fn fly(&self) {
        // default: do nothing / not supported
    }

    fn run(&self) {
        // default: do nothing / not supported
    }
}

trait Sound {
    fn bark(&self) {
    }

    fn chirp(&self) {
    }

    fn mimik(&self) {
    }
}
impl Movement for Parrot {
    fn fly(&self) {
        println!("Parrot is flying 🦜");
    }
}

impl Sound for Parrot {
    fn mimik(&self) {
        println!("Parrot is mimicking sounds 🎤");
    }
}

impl Movement for Sparrow {
    fn fly(&self) {
        println!("Sparrow is flying 🐦");
    }
}

impl Sound for Sparrow {
    fn chirp(&self) {
        println!("Sparrow is chirping 🎶");
    }
}

impl Movement for Dog {
    fn run(&self) {
        println!("Dog is running 🐕");
    }
}

impl Sound for Dog {
    fn bark(&self) {
        println!("Dog is barking 🐶");
    }
}

fn main() {
    let parrot = Parrot;
    let sparrow = Sparrow;
    let dog = Dog;

    parrot.fly();
    parrot.mimik();

    sparrow.fly();
    sparrow.chirp();

    dog.run();
    dog.bark();
}

