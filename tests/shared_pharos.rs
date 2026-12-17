// Tested:
//
// ✔ Use a SharedPharos confronted by backpressure and using the lock.
// ✔ Observing does not wait while a notify waits for a full observer.
// ✔ Several notify waiting for the same full observer all complete (no lost wake up).
// ✔ After a filter panicked while the lock was held, SharedPharos keeps working.
// - A more involved test. Probably keep a global datastructure which records the order of operations
//   and then assert everything happens in the expected order. Eg. verifies that the back pressure is
//   actually doing something.
//
//
mod common;

use common::{ import::*, * };


#[ async_std::test ]
//
async fn basic()
{
	let mut shared = Shared::new();
	let mut events = shared.observe( Channel::Bounded(1).into() ).expect( "observe" );

	shared.start( AsyncStd );
	drop( shared );

	assert!( matches!(events.next().await.unwrap(), SharedEvent { .. }) );
	assert!( matches!(events.next().await.unwrap(), SharedEvent { .. }) );
	assert!( matches!(events.next().await.unwrap(), SharedEvent { .. }) );
	assert!( matches!(events.next().await.unwrap(), SharedEvent { .. }) );
	assert_eq!( None, events.next().await );
}


// Fill the channel of a bounded observer, so the next notify has to wait for it.
//
#[ cfg(not( target_arch = "wasm32" )) ]
//
async fn full_observer( ph: &SharedPharos<u8> ) -> Events<u8>
{
	let full = ph.observe_shared( Channel::Bounded(1).into() ).expect( "observe" );

	ph.notify(1).await.expect( "notify" );

	full
}



// Observing must not wait for a notify that waits for a full observer.
//
#[ cfg(not( target_arch = "wasm32" )) ]
#[ async_std::test ]
//
async fn observe_while_full()
{
	let     ph   = SharedPharos::<u8>::default();
	let mut full = full_observer( &ph ).await;
	let     ph2  = ph.clone();

	let notify = async_std::task::spawn( async move
	{
		ph2.notify(2).await
	});

	// Give the notify the time to start waiting.
	//
	async_std::task::sleep( Duration::from_millis(50) ).await;

	// observe_shared doesn't return a future, so observe on another thread to time out if it doesn't return.
	//
	let (tx, rx) = std::sync::mpsc::channel();
	let ph3      = ph.clone();

	thread::spawn( move || tx.send( ph3.observe_shared(ObserveConfig::default()) ) );


	let mut new = rx

		.recv_timeout( Duration::from_secs(2)           )
		.expect      ( "observe_shared should not wait" )
		.expect      ( "observe" );


	assert_eq!( full.next().await, Some(1) );
	assert_eq!( full.next().await, Some(2) );

	notify.await.expect( "notify" );

	assert_eq!( new.next().await, Some(2) );
}



// futures channels only store one waker per sender. Notify calls take turns, so they don't
// overwrite each others waker.
//
#[ cfg(not( target_arch = "wasm32" )) ]
#[ async_std::test ]
//
async fn notify_waiting_together()
{
	let     ph         = SharedPharos::<u8>::default();
	let mut full       = full_observer( &ph ).await;
	let     (ph2, ph3) = ( ph.clone(), ph.clone() );

	let a = async_std::task::spawn( async move
	{
		ph2.notify(2).await
	});

	let b = async_std::task::spawn( async move
	{
		ph3.notify(3).await
	});

	async_std::task::sleep( Duration::from_millis(50) ).await;


	let read = async
	{
		let mut got = vec![full.next().await, full.next().await, full.next().await];

		got.sort();
		got
	};


	let (got, _) = async_std::future::timeout( Duration::from_secs(2), join(read, join(a, b)) )

		.await
		.expect( "all notify calls should complete" );


	assert_eq!( got, vec![Some(1), Some(2), Some(3)] );
}



// A filter that panics poisons the std mutex while notify holds it. That must not make
// the SharedPharos unusable.
//
#[ cfg(not( target_arch = "wasm32" )) ]
#[ async_std::test ]
//
async fn filter_panic()
{
	let ph = SharedPharos::<u8>::default();


	let mut panics = ph

		.observe_shared( ObserveConfig::default().filter(|evt| if *evt == 0 { panic!( "filter" ) } else { true }) )
		.expect( "observe" );


	let res = AssertUnwindSafe( ph.notify(0) ).catch_unwind().await;

	assert!( res.is_err(), "the filter should have panicked" );

	let mut other = ph.observe_shared( ObserveConfig::default() ).expect( "observe after panic" );

	ph.notify(1).await.expect( "notify after panic" );

	assert_eq!( panics.next().await, Some(1) );
	assert_eq!( other .next().await, Some(1) );
}
