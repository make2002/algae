use crate::array::array::Array;

#[derive(Clone, Copy)]
enum ResizeInformation {
    DepthMutation(usize),
    SizeMutation(usize),
}

pub struct GeneticNeuralNetwork {
    input_size:usize,
    output_size:usize,
    weights:Vec<Array<f64>>,
    biases:Vec<Array<f64>>,
    activation_function:ActivationFunction,
    resize_history:Vec<ResizeInformation>,
}

impl GeneticNeuralNetwork {
    pub fn new(input_size:usize, output_size:usize, activation_function:ActivationFunction) -> Self {
        let mut weights = Vec::<Array<f64>>::with_capacity(1); 
        let mut biases = Vec::<Array<f64>>::with_capacity(1); 
        weights.push(Array::new_filled((output_size, input_size), 1.0));
        biases.push(Array::new_filled((1, output_size), 1.0));

        GeneticNeuralNetwork {
            input_size,
            output_size,
            weights,
            biases,
            activation_function,
            resize_history:Vec::<ResizeInformation>::new(),
        }
    }

    pub fn propagate(&self, input:Array<f64>) -> Array<f64> {
        let mut temp = input.clone();
        for i in 0..self.weights.len() {
            temp = apply!(
                self.activation_function,
                self.weights[i].clone() * temp.clone() + self.biases[i].clone()
            );
        }
        temp
    }

    // Every Bias represents a Node, as any change to the topology includes any bias.
    // Mutation:
    //      1. Bias mutation: A bias is mutated
    //      2. Weight mutation: A weight is mutated
    //      3. Depth mutation:
    //          Pick weights and biases A_w, and A_b, and B_w, B_b,
    //          where weight matricies are size m_a, n_a and m_b, n_b.
    //          By implication, size of A_b is m_a, and m_a = n_b
    //          Insert C_w, C_b, sucht that:
    //          C_w is an identitymatrix of size m_a
    //          c_b is empty
    //      4. Size mutation:
    //          Pick weights and biases A_w, and A_b, and B_w, B_b,
    //          where weight matricies are size m_a, n_a and m_b, n_b.
    //          Apppend zero_vector as the last row of A_w.
    //          Apppend zero_vector as the last column of B_w.
    //          Apppend 0 as the last element of A_b.
    // Both depth and sizs mutation only change the topology, 
    // not the outcome of propagtion.
    // Save the size and depth mutation information on the 
    // Genotype and resize individuals upon reproduction.

    pub fn mutate_weight(&mut self, rng:ThreadRng)
}

pub struct Population {
    population:Vec<(GeneticNeuralNetwork, f64)>,
}

impl Population {
    fn sort(&mut self) {
        self.population.sort_by(|(_, a), (_, b)| a.cmp(&b));
    }
}