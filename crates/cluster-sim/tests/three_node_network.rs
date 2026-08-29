use std::{io, time::Duration};

use oltp_lab_cluster_sim::THREE_NODE_NAMES;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    time::timeout,
};
use turmoil::net::{TcpListener, TcpStream};

const PORT: u16 = 7_979;

async fn serve_identity(node: &'static str) -> io::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", PORT)).await?;
    let (mut stream, _) = listener.accept().await?;
    stream.write_all(node.as_bytes()).await
}

async fn read_identity(node: &'static str) -> io::Result<String> {
    let mut stream = TcpStream::connect((node, PORT)).await?;
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await?;
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn run_partition_scenario(seed: u64) -> turmoil::Result {
    let mut builder = turmoil::Builder::new();
    builder
        .rng_seed(seed)
        .simulation_duration(Duration::from_secs(10));
    let mut simulation = builder.build();

    for node in THREE_NODE_NAMES {
        simulation.host(node, move || async move {
            serve_identity(node).await?;
            Ok(())
        });
    }

    simulation.client("client", async {
        turmoil::partition("client", "node-3");

        assert_eq!(read_identity("node-1").await?, "node-1");
        assert_eq!(read_identity("node-2").await?, "node-2");
        assert!(
            timeout(Duration::from_secs(1), TcpStream::connect(("node-3", PORT)))
                .await?
                .is_err()
        );

        turmoil::repair("client", "node-3");
        assert_eq!(read_identity("node-3").await?, "node-3");

        Ok(())
    });

    simulation.run()
}

#[test]
fn simulation_three_nodes_survive_one_partition_and_repair() -> turmoil::Result {
    for seed in 0..16 {
        run_partition_scenario(seed)?;
    }

    Ok(())
}
