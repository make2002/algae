
#[derive(Clone, Copy)]
pub enum ActivationFunction{
    Perceptron,
    Sigmoid,
    Tanh,
    ReLU,
    LeakyReLu,
    Elu,
    Softmax,
    Softplus,
}

impl ActivationFunction {
    fn perceptron(value:f64) -> f64 {
        f64::signum(value)
    }

    fn perceptron_derivative(value:f64) -> f64 {
        0.
    }
    
    fn sigmoid(value:f64) -> f64 {
        1.0 / 1.0 + (-value).exp()
    }
    
    fn sigmoid_derivative(value:f64) -> f64 {
        (-value).exp() / ((-2. * value).exp() + 2. * (-value).exp() + 1.)
    }
    
    fn tanh(value:f64) -> f64 {
        value.tanh()
    }
    
    fn tanh_derivative(value:f64) -> f64 {
        1. - value.tanh().powf(2.)
    }
    
    fn relu(value:f64) -> f64 {
        value.max(0.)
    }
    
    fn relu_derivative(value:f64) -> f64 {
        if value > 0. {
            1.
        } else {
            0.
        }
    }
    
    fn leaky_relu(value:f64) -> f64 {
        if value < 0. {
            0.1 * value
        } else {
            value
        }
    }
    
    fn leaky_relu_derivative(value:f64) -> f64 {
        if value < 0.0 {
            0.1
        } else {
            1.
        }
    }
    
    fn elu(value:f64) -> f64 {
        if value < 0.0 {
            value.exp() - 1.0
        } else {
            value
        }
    }
    
    fn elu_derivative(value:f64) -> f64 {
        if value < 0.0 {
            value.exp()
        } else {
            1.
        }
    }
    
    fn softmax(value:f64, divisor:f64) -> f64 {
        value.exp() / divisor
    }
    
    fn softmax_derivative(value:f64, divisor:f64) -> f64 {
        value.exp() / divisor
    }
    
    fn softplus(value:f64) -> f64 {
        (1.0 + value.exp()).ln()
    }
    
    fn softplus_derivative(value:f64) -> f64 {
        value.exp() / (value.exp() + 1.)
    }
}

#[macro_export]
macro_rules! apply {
    ( $function:expr, $arr:expr ) => {
        match $function {
            ActivationFunction::Perceptron => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::perceptron($arr[(row, col)]);
                    }
                }
                $arr
            },
            ActivationFunction::Sigmoid => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::sigmoid($arr[(row, col)]);
                    }
                }       
                $arr         
            },
            ActivationFunction::Tanh => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::tanh($arr[(row, col)]);
                    }
                }    
                $arr              
            },
            ActivationFunction::ReLU => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::relu($arr[(row, col)]);
                    }
                }   
                $arr               
            },
            ActivationFunction::LeakyReLu => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::leaky_relu($arr[(row, col)]);
                    }
                }      
                $arr            
            },
            ActivationFunction::Elu => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::elu($arr[(row, col)]);
                    }
                }
                $arr
            },
            ActivationFunction::Softmax => {
                let mut denominator = 0.0;
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        denominator = $arr[(row, col)].exp();
                    }
                }
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::softmax($arr[(row, col)], denominator);
                    }
                }
                $arr
            },
            ActivationFunction::Softplus => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::softplus($arr[(row, col)]);
                    }
                }    
                $arr              
            },
        }
    };
}

#[macro_export]
macro_rules! derivative {
    ( $function:expr, $arr:expr ) => {
        match $function {
            ActivationFunction::Perceptron => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::perceptron_derivative($arr[(row, col)]);
                    }
                }
                $arr
            },
            ActivationFunction::Sigmoid => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::sigmoid_derivative($arr[(row, col)]);
                    }
                }       
                $arr         
            },
            ActivationFunction::Tanh => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::tanh_derivative($arr[(row, col)]);
                    }
                }    
                $arr              
            },
            ActivationFunction::ReLU => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::relu_derivative($arr[(row, col)]);
                    }
                }   
                $arr               
            },
            ActivationFunction::LeakyReLu => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::leaky_relu_derivative($arr[(row, col)]);
                    }
                }      
                $arr            
            },
            ActivationFunction::Elu => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::elu_derivative($arr[(row, col)]);
                    }
                }
                $arr
            },
            ActivationFunction::Softmax => {
                let mut denominator = 0.0;
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        denominator = $arr[(row, col)].exp();
                    }
                }
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::softmax_derivative($arr[(row, col)], denominator);
                    }
                }
                $arr
            },
            ActivationFunction::Softplus => {
                for row in 0..$arr.size.1 {
                    for col in 0..$arr.size.0 {
                        $arr[(row, col)] = ActivationFunction::softplus_derivative($arr[(row, col)]);
                    }
                }    
                $arr              
            },
        }
    };
}
