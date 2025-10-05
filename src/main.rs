// Find roots of Quadratic Functions. 
use std::io;

fn main() {

    loop {
        println!("Quadratic Function options");
        println!("Option 1: Solve equation");
        println!("Option 2: Analyse equation");
        println!("Option 3: Exit");

        let choice = get_input("Choose option (1-3):") as i32;
        match choice {
            1 => {
                    let equation = create_equation();
                    solve_equation(&equation);
            },
            2  => {
                    let equation = create_equation();
                    analyse_equation(&equation);
            },
            3 => break,
            _ => println!("Invalid - please choose an option 1-3 ya silly goose"),
        }
    }
}

fn enter_coefficients() -> (f64, f64, f64){
    let a = get_input("Enter coefficient a:");
    let b = get_input("Enter coefficient b:");
    let c = get_input("Enter coefficient c:");
    (a, b, c)
}

fn create_equation() -> QuadraticEquation {
    let (a, b, c) = enter_coefficients();
    let equation = QuadraticEquation::new(a, b, c); // inputs of a,b,c from get_input are parsed into QuadraticEquation here
    equation
}

fn solve_equation(equation: &QuadraticEquation) {
    println!("Quadratic Equation Solver (a(x*x) + bx + c = 0");

    let discriminant = equation.discriminant();
    println!("discriminant: {}", discriminant);

    let (root1, root2) = equation.solve();
    println!("Root1 = {:?}, Root2 = {:?}", root1, root2);
}

fn analyse_equation(equation: &QuadraticEquation) {
    println!("Quadratic Equation Analyser");
    println!("a = {}, b = {}, c = {}", equation.a, equation.b, equation.c);

    let discriminant = equation.discriminant();
    let y_intercept = equation.y_intercept();
    let (vx, vy) = equation.vertex();
    let is_concave= equation.is_concave_up();
    let axis_symmetry = equation.axis_of_symmetry();

    println!("Discriminant = {}", discriminant);
    if discriminant > 0.0 {
            println!("Positive discriminant, roots exist.");
    }    else { 
            println!("Negative discriminant, no real roots / solutions. Floating parabola.");
    }
    println!("Y-intercept = {}", y_intercept);
    println!("Vertex = X{:.3}, Y{:.3}", vx, vy);
    println!("Is concave? {}", is_concave);
    println!("Axis of Symmetry = {}", axis_symmetry);
}


// field structuring
struct QuadraticEquation {
    a: f64,
    b: f64,
    c: f64,
}

// functionality of the field structuring - extension of the struct. 
impl QuadraticEquation {
    // Allows us to create a new instance, and fill the fields with  QuadraticEquation::new
    fn new(a:f64, b:f64, c:f64) -> QuadraticEquation {
        QuadraticEquation { a, b, c }
    }

    // calculates discriminant
    fn discriminant(&self) -> f64 {
        self.b * self.b - 4.0 * self.a * self.c // (b*b) - 4ac (discriminant calc formula)
    }

    fn y_intercept(&self) -> f64 {
        self.c
    }

    fn vertex(&self) -> (f64, f64) {
        let vertex_x: f64 = -self.b / (2.0 * self.a);
        let vertex_y: f64 = self.evaluate(vertex_x);
        (vertex_x, vertex_y)
    }

    fn is_concave_up(&self) -> bool {
        self.a > 0.0
    }
    
    fn axis_of_symmetry(&self) -> f64 {
        -self.b / (2.0 * self.a)
    }

    fn evaluate(&self, vertex_x: f64) -> f64 {
        self.a * vertex_x * vertex_x + self.b * vertex_x + self.c
    }

    // solves roots 
    fn solve(&self) -> (Option<f64>, Option<f64>) { // quadratic equations can only have <=2 roots, so only 2 options
        let discriminant = self.discriminant();

        // if discriminant > 0, we get 2 roots, if == 0, we get 1 root, and if discriminant < 0, we get none. 
        if discriminant > 0.0 {
            let sqrt_discriminant = discriminant.sqrt();
            let r1 = (-self.b + sqrt_discriminant) / (2.0 * self.a);
            let r2 = (-self.b - sqrt_discriminant) / (2.0 * self.a);
            (Some(r1), Some(r2))
        } else if discriminant == 0.0 {
            // dont actually need the discriminant, because it's = 0
            let r = -self.b / (2.0 * self.a);
            (Some(r), None)
        } else {
            (None, None)
        }
    }
}

fn get_input(prompt: &str) -> f64 {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input);
    input.trim().parse().expect("Please enter a valid number!")
}



