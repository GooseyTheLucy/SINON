// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::fs;
use std::io;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use futures_lite::StreamExt;
use zbus::{Proxy, connection};

use crate::Result;

const SESSION_BUS_ADDRESS: &str = "/tmp/session_appmgr";
const SERVICE: &str = "com.lge.hkmc.avn.appfunc.NotificationManager";
const REQUEST_PATH: &str = "/com/lge/hkmc/avn/appfunc/notification";
const RESPONSE_PATH: &str = "/com/lge/hkmc/avn/appfunc/appInterface";
const INTERFACE: &str = "com.lge.hkmc.avn.appfunc.appInterface";

const APP_ID: i32 = 250;
const CONFIRMATION_POPUP_ID: i32 = 900;
const SPINNER_POPUP_ID: i32 = 901;
const POPUP_TIMEOUT_MS: i32 = 60_000;
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(65);

const DISPLAY: i32 = 1;
const ACTION_REACTIVATE: i32 = 1;
const TYPE_TWO_BUTTON: i32 = 1;
const TYPE_LOADING: i32 = 8;

const BUTTON_NONE: i32 = 0;
const BUTTON_YES: i32 = 3;
const BUTTON_NO: i32 = 4;

const TITLE: &str = "Uninstall SINON?";
const MESSAGE: &str = "This will uninstall SINON and may leave your car unjailbroken with no re-entry point. Are you sure you want to continue?";

const LOADING_TITLE: &str = "Uninstalling SINON";
const LOADING_MESSAGE: &str = "Please wait while SINON is removed.";

struct Popup<'a> {
    popup_id: i32,
    action: i32,
    popup_type: i32,
    timeout_ms: i32,
    title: &'a str,
    message: &'a str,
    buttons: [i32; 3],
}

pub(crate) fn confirm_uninstall() -> Result<bool> {
    let (sender, receiver) = mpsc::sync_channel(1);

    thread::spawn(move || {
        let result = zbus::block_on(request_and_wait());
        let _ = sender.send(result);
    });

    match receiver.recv_timeout(RESPONSE_TIMEOUT) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "The uninstall confirmation timed out",
        )
        .into()),
        Err(RecvTimeoutError::Disconnected) => {
            Err(io::Error::other("The uninstall confirmation stopped unexpectedly").into())
        }
    }
}

async fn connect() -> Result<zbus::Connection> {
    let address = fs::read_to_string(SESSION_BUS_ADDRESS)?;

    Ok(connection::Builder::address(address.trim()).build().await?)
}

async fn send_popup(connection: &zbus::Connection, popup: &Popup<'_>) -> Result<()> {
    let proxy = Proxy::new(connection, SERVICE, REQUEST_PATH, INTERFACE).await?;

    proxy
        .call_method("NotifySystemPopupRequest", &(APP_ID, popup.encode()?))
        .await?;

    Ok(())
}

pub(crate) fn show_progress() -> Result<zbus::Connection> {
    zbus::block_on(async {
        let connection = connect().await?;
        let popup = Popup {
            popup_id: SPINNER_POPUP_ID,
            action: ACTION_REACTIVATE,
            popup_type: TYPE_LOADING,
            timeout_ms: POPUP_TIMEOUT_MS,
            title: LOADING_TITLE,
            message: LOADING_MESSAGE,
            buttons: [BUTTON_NONE; 3],
        };

        send_popup(&connection, &popup).await?;

        Ok(connection)
    })
}

async fn request_and_wait() -> Result<bool> {
    let popup = Popup {
        popup_id: CONFIRMATION_POPUP_ID,
        action: ACTION_REACTIVATE,
        popup_type: TYPE_TWO_BUTTON,
        timeout_ms: POPUP_TIMEOUT_MS,
        title: TITLE,
        message: MESSAGE,
        buttons: [BUTTON_NO, BUTTON_YES, BUTTON_NONE],
    };
    let connection = connect().await?;
    let response_proxy = Proxy::new(&connection, SERVICE, RESPONSE_PATH, INTERFACE).await?;

    let mut responses = response_proxy
        .receive_signal("NotifySystemPopupResponse")
        .await?;

    send_popup(&connection, &popup).await?;

    while let Some(response) = responses.next().await {
        let (app_id, popup_id, result, button): (i32, i32, i32, i32) =
            response.body().deserialize()?;

        if app_id == APP_ID && popup_id == CONFIRMATION_POPUP_ID {
            return Ok(result == 2 && button == BUTTON_YES);
        }
    }

    Ok(false)
}

impl Popup<'_> {
    fn encode(&self) -> io::Result<Vec<u8>> {
        let fields = [
            DISPLAY,
            self.action,
            self.popup_type,
            self.popup_id,
            self.timeout_ms,
            i32::try_from(self.title.len()).map_err(io::Error::other)?,
            i32::try_from(self.message.len()).map_err(io::Error::other)?,
            self.buttons[0],
            self.buttons[1],
            self.buttons[2],
        ];

        let mut encoded = Vec::with_capacity(
            fields.len() * size_of::<i32>() + self.title.len() + self.message.len(),
        );

        for field in fields {
            encoded.extend_from_slice(&field.to_le_bytes());
        }

        encoded.extend_from_slice(self.title.as_bytes());
        encoded.extend_from_slice(self.message.as_bytes());

        Ok(encoded)
    }
}
