struct Person {
    first_name: String,
    last_name: String,
    age: u8,
}

impl Person {
    // untuk membuat method, pastikan &self karena harus hanya mengirim reference
    // jika hanya 'self' saja, artinya ini memindahkan ownership stuct-nya, ini bahaya, maka harus &self.
    fn say_hello(&self, name: &str) {
        println!("Hello, {} my name is {}", name, self.first_name);
    }
}

struct GeoPoint(f64, f64);

impl GeoPoint {
    fn new(long: f64, lat: f64) -> GeoPoint {
        GeoPoint(long, lat)
    }
}

fn main() {
    let person = Person {
        first_name: String::from("Fuad"),
        last_name: String::from("Jabbar Dzakwan"),
        age: 24,
    };

    println!("Person 1: {}", person.first_name);
    println!("Person 1: {}", person.last_name);
    println!("Person 1: {}", person.age);

    person.say_hello("Eko");

    let person_2 = Person {
        first_name: String::from("Jhon"),
        last_name: String::from("Doe"),
        age: 24,
    };
    print_person(&person_2);

    // struct update syntax
    // pada dasarnya, sama kaya yang lain, variable struct itu defaultnya immutable,
    // kalo mau mutable juga bisa.

    let mut person_3 = Person {
        first_name: String::from("Jhon"),
        last_name: String::from("Doe"),
        age: 24,
    };

    person_3.first_name = String::from("Abraham");

    // contoh lain.
    let person_4 = Person {
        first_name: String::from("Jhon"),
        last_name: String::from("Doe"),
        age: 24,
    };
    print_person(&person_4);

    let person_4x = Person { ..person_4 };
    print_person(&person_4x);

    // namun perlu hati2 ketika ingin update field pada struct di heap
    // karena ketika pindah, jadi pindah ke instance baru, bukan di copy
    // kalo mau di clone.
    let person_5 = Person {
        first_name: person_4x.first_name.clone(),
        last_name: person_4x.last_name.clone(),
        age: person_4x.age.clone(),
        ..person_4x
    };
    println!("-----");
    print_person(&person_4x);
    print_person(&person_5);

    //
    let geo = GeoPoint(-12.32, 31.41);
    println!("Long: {}", geo.0);
    println!("Lat: {}", geo.1);

    // method di struct
    // gunakan impl lalu di ikuti nama struct yang akan di suntik oleh impl (implementation)
    // misalnya impl Person -> artinya struct Person sudah memilki impl (method) misalnya say_hello
    // untuk mengambil field dari instance di structnya gunakan &self dan harus di parameter pertama.

    // associated function
    // setiap function yang didalam impl, itu disebut associated function. karena terkait dengan tipe data yang ditentukan di impl
    // associated function memiliki parameter self (&self) artinya adalah method dan di panggil setelah kita memnbuat instancenya
    // namun kita juga bisa membuat associated function tanpa parameter self, yang artinya tidak terhubung ke instance-nya
    // untuk memanggil associated function cukup gunakan :: dari nama instance-nya.
    // biasanya associated function bukan method, melainkan digunakan untuk membuat instance dari Type-nya.

    // karena ini tidak ada &self, artinya tidak terikat oleh instance-nya
    // cara panggil nya cukup gunakan NamaIstance::associatied_function
    // associated function seperti ini agak seperti mirip seperti static method jika di java.

    // ohiya interupsi, associated function itu jika tanpa ada &self
    // kalo ada &self itu baru method.
    let geo_point1: GeoPoint = GeoPoint::new(-10.12, 92.123);
    println!("Long {}", geo_point1.0);
    println!("Lat {}", geo_point1.1);
}

fn print_person(person: &Person) {
    println!("Person : {}", person.first_name);
    println!("Person : {}", person.last_name);
    println!("Person : {}", person.age);
}
