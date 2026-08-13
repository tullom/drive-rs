# PMS5003 Air Quality Sensor

It's August 2026, and something that's been in the news recently has been the wildfires. It's especially relevant for me, because I live in the Pacific Northwestern United States. In the wake of Washington state's fourth consecutive statewide drought emergency, due to high temperatures and record low snowpack, the eastern half of the state is experiencing numerous wildfires, some of which are over one hundred thousand acres and growing. Aside from the huge ecological damage this is causing, there is also the issue of unhealthy air quality in areas close to the fires. This week, the wind pattern shifted and blew the smoke westward to Seattle.

## Why this sensor?

I am concerned for my health, so I want to build an air quality monitor. Of course, there are many off-the-shelf products that will do this. However, what's the fun in that? Let's take this opportunity to build it ourselves using embedded Rust.

After doing some preliminary research, I found that the main pollutant in wildfire smoke is PM2.5 particles, that is, particles that are 2.5 microns or less in size. The PMS5003 is a low-cost, easy-to-procure air quality sensor that measures exactly that.
