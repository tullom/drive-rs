# Reading the datasheet

Next we need to read the datasheet to understand how to get data out of the
sensor.

The datasheet can be found [here](https://cdn-shop.adafruit.com/product-files/3686/plantower-pms5003-manual_v2-3.pdf).

## Electrical connections

Firstly, let's look at the electrical connection. The PMS5003 is powered by 5V,
but its UART logic levels operate at 3.3V. We will be using the Pico de Gallo to
test, [which itself runs at 3.3V](https://balbi.sh/pico-de-gallo/hardware/pinout.html), so we will need an external 5V supply to power
the sensor.

This is also good practice, because the sensor draws a fair amount of current to
run the motor in its fan, as well as the laser diode it uses to measure
particulates. It is never a good idea to pull that much current from a
microcontroller or its onboard regulator, unless it is a high-current regulator.

Next we will hook up the GPIO lines to the `SET` and `RESET` pins on the sensor.
`SET` connects to GPIO 0 on the Pico de Gallo, with that line pulled up to 3.3V
through a 10K resistor. `RESET` connects to GPIO 1 and is pulled up the same
way. `RESET` is active low, so when we want to reset the sensor we drive that
line low.

Finally we connect the UART. The RX line on the sensor goes to the TX line on
the Pico de Gallo, and the TX line on the sensor goes to the RX line on the Pico
de Gallo.

> [!NOTE]
> UART makes sense as a good choice here, because it is more robust over longer
> distances than I2C or SPI. We may well want to install this sensor far away
> from our microcontroller, in an industrial setting for example.

One last tip: don't forget to tie all the grounds together. The Pico de Gallo
ground, the sensor ground, and the power supply ground all need to be connected.

## Operating modes

The sensor has two modes, active and passive. Active is the one it starts out
in.

### Active mode

In active mode the fan is always on, and the sensor continuously takes readings
and reports them on the UART line. The datasheet says that when air quality is
stable, the sensor reports about once every couple of seconds. When air quality
is deteriorating rapidly, it starts sending faster, at roughly one measurement
every half second.

That responsiveness is useful for industrial applications where air quality can
change quickly. The tradeoff is more power draw, a noisier device since the fan
never stops, and a shorter lifespan. Running the fan and the laser diode
continuously, the sensor is only rated for around three years.

### Passive mode

Passive mode uses a command-response style interface instead. The host initiates
a measurement by writing a frame to the sensor, and the sensor replies with data
in the same format as active mode. Switching to passive mode is just a matter of
sending a command.
