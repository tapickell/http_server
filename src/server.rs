mod server {

    struct Server {
        address: String,
    }

    impl Server {
        fn new(address: String) -> Server {
            Server { address }
        }

        fn run(&self) {}
    }
}
