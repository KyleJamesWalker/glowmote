//! The btleplug / blec radio from `glowmote-ble`, used on desktop and Android.

use std::time::Duration;

use glowmote_ble::{Found, Light};
use glowmote_core::ideal;

use crate::{LightInfo, Link, Radio};

pub struct Ble;

impl Radio for Ble {
    type Found = Found;
    type Link = Light;

    fn name(found: &Found) -> &str {
        &found.name
    }

    async fn scan(&self, duration: Duration) -> anyhow::Result<Vec<Found>> {
        glowmote_ble::scan(duration).await
    }

    async fn connect(&self, found: Found) -> anyhow::Result<Light> {
        Light::connect(found).await
    }
}

impl Link for Light {
    fn name(&self) -> &str {
        &self.name
    }

    async fn send(&mut self, plain: &ideal::Packet) -> anyhow::Result<Option<String>> {
        Light::send(self, plain).await
    }

    async fn send_unacked(&mut self, plain: &ideal::Packet) -> anyhow::Result<()> {
        Light::send_unacked(self, plain).await
    }

    async fn send_scene(&mut self, header: &ideal::Packet, frame: &[u8]) -> anyhow::Result<bool> {
        Light::send_scene(self, header, frame).await
    }

    async fn send_diy_upload(&mut self, upload: &ideal::DiyUpload) -> anyhow::Result<bool> {
        Light::send_diy_upload(self, upload).await
    }

    async fn send_rhythm(&mut self, plain: &ideal::Packet) -> anyhow::Result<()> {
        Light::send_rhythm(self, plain).await
    }

    async fn disconnect(self) -> anyhow::Result<()> {
        Light::disconnect(self).await
    }

    async fn info(&mut self) -> anyhow::Result<LightInfo> {
        Ok(LightInfo {
            name: self.name.clone(),
            model: self.read_model().await?,
            firmware: self.versions().await?,
        })
    }
}
