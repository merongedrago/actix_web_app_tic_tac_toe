# Meron_Gedrago_mini_project_4


## Structure for this project 

```
.
├── Cargo.lock
├── Cargo.toml
├── Dockerfile
├── Makefile
├── README.md
├── src
│   └── main.rs
├── static
│   └── index.html
└── visuals

```

## Purpose of the project 

This project aims to create a actix web service and then deploying the Docker image locally on Docker. 

## Steps taken 

### 1. Create Actix web

I created an [Actix](https://actix.rs/docs/getting-started) web app that players can play tic tac toe with editing the rust and index.html files. 

### 2. Create the image 

After the webapp was done, I created Docker image using `docker build -t actix1 .`which will execute the commands in the Dockerfile that include making a copy of all the files in our source and creating a binary for the Docker image. Once the image was build, I ran `docker run -d -p 5050:4080 actix1` to see the website.

![Image1](visuals/Terminal.png)

![Image2](visuals/Image.png)

![Image3](visuals/Container.png)

### 3. Check the website 

After the last step, go to Docker app on local computer and check the image and the container that have been created. When I click on it, I can see the web app and interact with it. 

![Image4](visuals/Deploy.png)

![Image5](visuals/Game.png)

# References 

[Actix web documentation](https://actix.rs/docs/getting-started)