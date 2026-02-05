use std::io;

#[derive(Debug, Clone, PartialEq)]
enum PowerSetting {
    Off,
    Sleep,
    Reboot,
    Shutdown,
    Hibernate,
}
// }

// fn match_option(setting: &PowerSetting)-> String {
//     match setting {
//         PowerSetting::Off => String::from("1"),
//         PowerSetting::Sleep => String::from("2"),
//         PowerSetting::Reboot => String::from("3"),
//         PowerSetting::Shutdown => String::from("4"),
//         PowerSetting::Hibernate => String::from("5")
//     }
// }

fn print_power_status(setting: &PowerSetting) {
    match setting {
        PowerSetting::Off => {
            println!("System Powering Off...")
        },
        PowerSetting::Sleep => {
            println!("Entering Sleep mode...")
        },
        PowerSetting::Reboot =>{
            println!("System Restarting...")
        },
        PowerSetting::Shutdown => {
            println!("System Shutting down...")
        },
        PowerSetting::Hibernate => {
            println!("System Hibernating...")
        }
    }
}

fn main() {
    
    let mut flag = true;

    while flag {

                println!("
                **************System Power Settings**************
                **************Press 'Power Off'  to Power off**************
                **************Press 'Sleep'  to Sleep**************
                **************Press 'Reboot'  to Reboot**************
                **************Press 'Shut Down'  to Shut Down**************
                **************Press 'Hibernate'  to Hibernate**************
                                ");
                let mut user_input = String::new();

                io::stdin()
                .read_line(&mut user_input)
                .expect("Failed");

                let user_input = user_input.trim().to_lowercase();


                if user_input == String::from("power off") {
                print_power_status(&PowerSetting::Off);
                flag = false;
                } 

                else if user_input == String::from("sleep") {
                print_power_status(&PowerSetting::Sleep);
                flag = false;
                }

                else  if user_input == String::from("reboot") {
                print_power_status(&PowerSetting::Reboot);
                flag = false;
                } 
                else if user_input == String::from("shut down") {
                print_power_status(&PowerSetting::Shutdown);
                flag = false;

                } 
                else if user_input == String::from("hibernate") {
                print_power_status(&PowerSetting::Hibernate);
                flag = false;
        }

    }

}