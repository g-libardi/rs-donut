use core::time;
use std::{f64::{INFINITY, consts::PI}, io::{self, stdout}, ops::{Add, Mul, Neg, Sub}, os::linux::raw::stat, thread::{self, sleep}, time::Duration};

use crossterm::{cursor::MoveTo, event::{self, Event, KeyCode, KeyEvent}, execute, style::{Color, Print, Stylize}, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode}};

use crate::linear_algebra::vec3::{Vec3};

pub mod linear_algebra;

pub mod screen;

fn rot_z(v: &Vec3, theta: f64) -> Vec3 {
    let m = [
        Vec3::new(theta.cos(), theta.sin().neg(), 0.),
        Vec3::new(theta.sin(), theta.cos(), 0.),
        Vec3::new(0., 0., 1.),
    ];

    v * m
}

fn rot_y(v: &Vec3, theta: f64) -> Vec3 {
    let m = [
        Vec3::new(theta.cos(), 0., theta.sin()),
        Vec3::new(0., 1., 0.),
        Vec3::new(theta.sin().neg(), 0., theta.cos()),
    ];

    v * m
}

fn rot_x(v: &Vec3, theta: f64) -> Vec3 {
    let m = [
        Vec3::new(1., 0., 0.),
        Vec3::new(0., theta.cos(), -theta.sin()),
        Vec3::new(0., theta.sin(), theta.cos()),
    ];

    v * m
}

fn main() -> io::Result<()> {
    let n_rings = 512.;
    let n_ring_steps = 512.;
    let mut vertices: Vec<Vec3> = vec![];
    let mut normals: Vec<Vec3> = vec![];
    let ring_radius= 0.2;
    let hole_radius: f64 = 0.2;

    
    for i in 0..n_rings as i32 {
        let ti = i as f64 / n_rings * PI * 2.;
        for j in 0..n_ring_steps as i32 {
            let tj = j as f64 / n_ring_steps * PI * 2.;
            let mut v = Vec3 {
                x: ring_radius,
                y: 0.,
                z: 0.,
            };

            v = rot_y(&v, tj);
            let n = v.normalize();
            
            v.x += ring_radius + hole_radius;
            v = rot_z(&v, ti);

            let n = rot_z(&n, ti);
            normals.push(n);
            vertices.push(v);
        }
    }


    // rendering
    const WIDTH: usize = 200;
    const HEIGHT: usize = 200;
    const ASPECT: f64 = WIDTH as f64 / HEIGHT as f64;
    const Z_FAR: f64 = 1.5;
    const Z_NEAR: f64 = 0.1;
    let mut light: Vec3 = Vec3 {
        x: -1.,
        y: -0.,
        z: -1.,
    }.normalize();

    // camera
    fn apply_camera(v: &Vec3) -> Vec3 {
        let fov = 1.5;
        let f = 1. / (fov/2. as f64).tan();
        Vec3 {
            x: v.x * f / ASPECT,
            y: v.y * f,
            z: v.z * (Z_FAR + Z_NEAR) / (Z_NEAR - Z_FAR) + (2. * Z_FAR * Z_NEAR) / (Z_NEAR - Z_FAR)
        }
    }


    let mut buffer = [0 as u8; WIDTH * HEIGHT];
    let mut z_buffer = [INFINITY; WIDTH * HEIGHT];
    let mut angle = 0.;

    // change terminal color to black background and white text
    print!("\x1B]11;#000000\007");
    print!("\x1B]10;#FFFFFF\007");

    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    enable_raw_mode()?;

    #[derive(Default)]
    struct State {
        light_rotation: Vec3,
        cam_rotation: Vec3,
        donut_rotation: Vec3,
    }

    let mut state = State::default();

    let mut running = true;
    while running {
        // event logic
        if event::poll(Duration::from_millis(1))? {
            match event::read()? {
                Event::Key(key) => {
                    match key.code {
                        KeyCode::Left => {
                            if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                                // Shift + Left: rotate donut left (Y-axis)
                                state.donut_rotation.y = state.donut_rotation.y.add(0.1);
                            } else {
                                // Left: rotate light left (Y-axis)
                                state.light_rotation.y = state.light_rotation.y.add(0.1);
                            }
                        },
                        KeyCode::Right => {
                            if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                                // Shift + Right: rotate donut right (Y-axis)
                                state.donut_rotation.y = state.donut_rotation.y.sub(0.1);
                            } else {
                                // Right: rotate light right (Y-axis)
                                state.light_rotation.y = state.light_rotation.y.sub(0.1);
                            }
                        },
                        KeyCode::Up => {
                            if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                                // Shift + Up: rotate donut up (X-axis)
                                state.donut_rotation.x = state.donut_rotation.x.add(0.1);
                            } else {
                                // Up: rotate light up (X-axis)
                                state.light_rotation.x = state.light_rotation.x.add(0.1);
                            }
                        },
                        KeyCode::Down => {
                            if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                                // Shift + Down: rotate donut down (X-axis)
                                state.donut_rotation.x = state.donut_rotation.x.sub(0.1);
                            } else {
                                // Down: rotate light down (X-axis)
                                state.light_rotation.x = state.light_rotation.x.sub(0.1);
                            }
                        },
                        KeyCode::Enter => {
                            state = State::default();
                        }
                        KeyCode::Char('q') => {
                            running = false;
                        }
                        _ => {}
                    }
                },
                _ => {
                }
            }
            continue;
        }

        
        // main logic
        buffer.fill(0);
        z_buffer.fill(INFINITY);
        print!("\x1b[H");
        angle += 0.01;

        // -- Dynamic --
        // light = rot_x(&light, state.light_rotation.x);
        // light = rot_y(&light, state.light_rotation.y);
        // light = rot_z(&light, state.light_rotation.z);

        for (i, v) in (&vertices).into_iter().enumerate() {
            let n = normals[i];
            // World transformations
            // Dynamic
            let n = rot_x(&n, state.donut_rotation.x);
            let n = rot_y(&n, state.donut_rotation.y);
            let n = rot_z(&n, state.donut_rotation.z);
            let v = rot_x(&v, state.donut_rotation.x);
            let v = rot_y(&v, state.donut_rotation.y);
            let v = rot_z(&v, state.donut_rotation.z);
            let light = rot_x(&light, state.light_rotation.x);
            let light = rot_y(&light, state.light_rotation.y);
            let light = rot_z(&light, state.light_rotation.z);
            
            // Camera to screen
            let z_b = -v.z;
            let v = apply_camera(&v);
            let x_screen = (v.x/2. + 0.5) * WIDTH as f64;
            let y_screen = (v.y/2. + 0.5) * HEIGHT as f64;
            
            // Write to buffers
            let index: usize = x_screen.round() as usize + y_screen.round() as usize * WIDTH;
            if index > WIDTH * HEIGHT || z_buffer[index] < z_b {
                continue;
            }
            z_buffer[index] = z_b;

            let light_angle = (n*light / (n.magnitude() * light.magnitude())).acos();
            let light_level = (light_angle / PI - 0.5).max(0.) * 2.;  // 0 to 1 based on linear degree value
            let light_level = light_level.mul(PI/2.).sin();  // smooth out the transition
            buffer[index] = (light_level * 255.).round() as u8;
            // buffer[index] = LUMINANCES[(light_level * LUMINANCES.len().sub(1) as f64) as usize];
        }

        let mut frame_buffer = String::new();
        for i in 0..HEIGHT {
            for j in 0..WIDTH {
                let light_level = buffer[j + i*WIDTH];
                let color = Color::Rgb { r: light_level, g: light_level, b: light_level };

                frame_buffer.push_str(
                    &"██".with(color).to_string()
                );
                // let light_level = 1;
            }
            frame_buffer.push_str("\r\n");
        };
        execute!(
            stdout,
            MoveTo(0, 0),
            Print(&frame_buffer)
        )?;
        thread::sleep(Duration::from_millis(10));
    };

    disable_raw_mode()?;
    execute!(stdout, LeaveAlternateScreen)?;
    Ok(())
}
