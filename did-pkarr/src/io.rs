use std::{future::Future, time::SystemTime};

use futures_lite::future::block_on;
pub use pkarr::Client;
use pkarr::{ResolvePolicy, Timestamp, errors::ResolveError};

use crate::{
	DidPkarr, DidPkarrDocument,
	doc::{ToPkarrErr, TryFromSignedPacketErr},
};

/// Blocking adapter for the asynchronous pkarr client.
#[derive(Debug, Clone)]
pub struct ClientBlocking(Client);

impl From<Client> for ClientBlocking {
	fn from(client: Client) -> Self {
		Self(client)
	}
}

#[derive(Debug, thiserror::Error)]
pub enum ResolveErr {
	#[error("could not resolve with PKARR")]
	NotFound,
	#[error("failed to resolve with pkarr client")]
	IoErr(#[source] ResolveError),
	#[error("failed to convert from pkarr into DID Document")]
	Invalid(#[from] TryFromSignedPacketErr),
}

#[derive(Debug, thiserror::Error)]
pub enum PublishErr {
	#[error("failed to convert from DID Document to pkarr")]
	ToPkarr(#[from] ToPkarrErr),
	#[error("failed to publish with pkarr client")]
	IoErr(#[from] pkarr::errors::PublishError),
}

pub trait PkarrClientExt {
	/// Like [`pkarr::Client::resolve`] but for DIDs.
	fn resolve(
		&self,
		did: &DidPkarr,
	) -> impl Future<Output = Result<DidPkarrDocument, ResolveErr>> + Send;

	/// Query the network for the most recent DID document, bypassing the cache.
	fn resolve_most_recent(
		&self,
		did: &DidPkarr,
	) -> impl Future<Output = Result<DidPkarrDocument, ResolveErr>> + Send;

	/// Like [`pkarr::Client::publish`] but for DIDs.
	fn publish(
		&self,
		doc: &DidPkarrDocument,
		timestamp: Option<Timestamp>,
		signing_key: &ed25519_dalek::SigningKey,
	) -> impl Future<Output = Result<(), PublishErr>> + Send;
}

pub trait PkarrClientBlockingExt {
	/// Like [`pkarr::Client::resolve`] but for DIDs.
	fn resolve(&self, did: &DidPkarr) -> Result<DidPkarrDocument, ResolveErr>;

	/// Query the network for the most recent DID document, bypassing the cache.
	fn resolve_most_recent(
		&self,
		did: &DidPkarr,
	) -> Result<DidPkarrDocument, ResolveErr>;

	/// Like [`pkarr::Client::publish`] but for DIDs.
	fn publish(
		&self,
		doc: &DidPkarrDocument,
		timestamp: Option<Timestamp>,
		signing_key: &ed25519_dalek::SigningKey,
	) -> Result<(), PublishErr>;
}

async fn resolve_with_policy(
	client: &Client,
	did: &DidPkarr,
	policy: ResolvePolicy,
) -> Result<DidPkarrDocument, ResolveErr> {
	let public_key = pkarr::PublicKey::try_from(did.as_pubkey()).unwrap();
	let packet =
		client
			.resolve(&public_key, policy)
			.await
			.map_err(|err| match err {
				ResolveError::NotFound => ResolveErr::NotFound,
				other => ResolveErr::IoErr(other),
			})?;
	Ok(packet.try_into()?)
}

impl PkarrClientExt for Client {
	async fn resolve(&self, did: &DidPkarr) -> Result<DidPkarrDocument, ResolveErr> {
		resolve_with_policy(self, did, ResolvePolicy::CacheFirst).await
	}

	async fn resolve_most_recent(
		&self,
		did: &DidPkarr,
	) -> Result<DidPkarrDocument, ResolveErr> {
		resolve_with_policy(self, did, ResolvePolicy::NetworkOnly).await
	}

	async fn publish(
		&self,
		doc: &DidPkarrDocument,
		timestamp: Option<Timestamp>,
		signing_key: &ed25519_dalek::SigningKey,
	) -> Result<(), PublishErr> {
		let timestamp = if let Some(timestamp) = timestamp {
			timestamp
		} else {
			SystemTime::now().into()
		};
		let signed_packet = doc.to_pkarr_packet(signing_key, timestamp)?;

		self.publish(&signed_packet).await?;
		Ok(())
	}
}

impl PkarrClientBlockingExt for ClientBlocking {
	fn resolve(&self, did: &DidPkarr) -> Result<DidPkarrDocument, ResolveErr> {
		block_on(PkarrClientExt::resolve(&self.0, did))
	}

	fn resolve_most_recent(
		&self,
		did: &DidPkarr,
	) -> Result<DidPkarrDocument, ResolveErr> {
		block_on(PkarrClientExt::resolve_most_recent(&self.0, did))
	}

	fn publish(
		&self,
		doc: &DidPkarrDocument,
		timestamp: Option<Timestamp>,
		signing_key: &ed25519_dalek::SigningKey,
	) -> Result<(), PublishErr> {
		block_on(PkarrClientExt::publish(
			&self.0,
			doc,
			timestamp,
			signing_key,
		))
	}
}
