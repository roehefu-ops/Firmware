//! 保存した内容をWi-Fi(UDP)でPCに送る
use core::net::Ipv4Addr;

use embassy_executor::Spawner;
use embassy_net::{
    Runner, StackResources,
    udp::{PacketMetadata, UdpSocket},
};
use embassy_time::{Duration, Timer, with_timeout};
use esp_hal::{peripherals::WIFI, rng::Rng};
use esp_radio::wifi::{
    AuthenticationMethodConfig, Config, ControllerConfig, Interface, WifiController,
    sta::StationConfig,
};
use static_cell::StaticCell;

pub struct ReportConfig {
    pub ssid: &'static str,
    pub password: &'static str,
    pub pc_ip: Ipv4Addr,
}

#[embassy_executor::task]
async fn net_task(mut runner: Runner<'static, Interface<'static>>) {
    runner.run().await
}

/// ACKを受け取れたら `true`。起動中に1回だけ呼ぶ。
pub async fn send(spawner: Spawner, wifi: WIFI<'static>, config: &ReportConfig, message: &str) -> bool {
    let station = Config::Station(
        StationConfig::default()
            .with_ssid(config.ssid.try_into().unwrap())
            .with_authentication(AuthenticationMethodConfig::Wpa2Personal(
                config.password.try_into().unwrap(),
            )),
    );
    let interface = Interface::station();
    let mut controller = WifiController::new(
        wifi,
        ControllerConfig::default().with_initial_config(station),
    )
    .unwrap();

    static RESOURCES: StaticCell<StackResources<3>> = StaticCell::new();
    let rng = Rng::new();
    let seed = (u64::from(rng.random()) << 32) | u64::from(rng.random());
    let (stack, runner) = embassy_net::new(
        interface,
        embassy_net::Config::dhcpv4(Default::default()),
        RESOURCES.init(StackResources::new()),
        seed,
    );
    spawner.spawn(net_task(runner).unwrap());

    while controller.connect_async().await.is_err() {
        Timer::after(Duration::from_secs(3)).await;
    }
    stack.wait_config_up().await;

    let mut rx_meta = [PacketMetadata::EMPTY; 2];
    let mut tx_meta = [PacketMetadata::EMPTY; 2];
    let mut rx_buf = [0u8; 128];
    let mut tx_buf = [0u8; 512];
    let mut socket = UdpSocket::new(stack, &mut rx_meta, &mut rx_buf, &mut tx_meta, &mut tx_buf);
    socket.bind(5001).unwrap();

    let mut reply = [0u8; 16];
    for _ in 0..10 {
        let _ = socket.send_to(message.as_bytes(), (config.pc_ip, 5000)).await;
        let received = with_timeout(Duration::from_secs(1), socket.recv_from(&mut reply)).await;
        if let Ok(Ok((n, _))) = received {
            if &reply[..n] == b"ACK" {
                return true;
            }
        }
    }
    false
}
