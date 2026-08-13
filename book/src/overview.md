# Overview

Rust is a great language. Memory safety is a  As an firmware engineer, ive had to write drivers for peripherals in C and C++ alot. After building so many drivers, ive noticed a pattern, building drivers is tedious with lots of boilerplate and is hard to share. Rust solves all these problems with a rich set of tools. Crates like device-driver make writing drivers quick to write, standard, and easy to debug. Embedded rust is maturing day by day and more companies are starting to adopt it for their development stacks.

After building some 
This book/ blog post Is intended to walk you through. Creating a peripheral driver, like for a sensor or peripheral, in embedded Rust. We will use tools such as Embedded-HAL, the device-driver crate , And. Pico-de-gallo, which is a open hardware platform that Allows for driver development on testing on a standard host device.

