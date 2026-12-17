use crate::{ import::*, Events, Observable, ObserveConfig, PharErr, Pharos };


/// A handy wrapper that allows using Pharos from a shared reference, eg. from several tasks.
///
/// ## Back pressure
///
/// Like [Pharos], notifying waits until all bounded observers have room for the event. Calls to
/// [notify](SharedPharos::notify) wait for each other, so while one bounded observer is full, every
/// notify waits until it reads an event. If the task that reads that observer calls `notify` on the same
/// `SharedPharos` before reading, it waits for itself and never continues. Observing with
/// [observe_shared](SharedPharos::observe_shared) does not wait for full observers. An observer
/// that subscribes while a notify is still waiting also receives that event, as it wasn't sent yet.
///
/// ## Filters, Clone and Drop of events
///
/// They run while SharedPharos holds its lock. Don't call [observe_shared](SharedPharos::observe_shared)
/// on the same `SharedPharos` from them: it would wait for itself forever.
//
#[ derive( Debug ) ]
//
pub struct SharedPharos<Event>
{
	inner: Arc< Inner<Event> >,
}


#[ derive( Debug ) ]
//
struct Inner<Event>
{
	// Puts notify calls in line, so only one task at a time waits for room in the channels of the
	// observers. A futures channel sender only stores the waker of the last task that polled it, so
	// with several tasks waiting on the same sender, the others would never be woken up.
	//
	notify: Mutex<()>,

	// Only ever locked for the duration of an operation that does not wait, never across an await, so
	// observing never waits for full observers.
	//
	pharos: StdMutex< Pharos<Event> >,
}



impl<Event> SharedPharos<Event>
{
	/// Create a SharedPharos object.
	//
	pub fn new( pharos: Pharos<Event> ) -> Self
	{
		Self
		{
			inner: Arc::new( Inner
			{
				notify: Mutex   ::new( ()     ) ,
				pharos: StdMutex::new( pharos ) ,
			}),
		}
	}



	/// Notify observers.
	//
	pub async fn notify( &self, evt: Event ) -> Result<(), PharErr> where Event: Clone
	{
		let     _turn = self.inner.notify.lock().await;
		let mut evt   = Some(evt);


		// Wait until all observers are ready, then send while still holding the lock, so the observers
		// we send to are the ones we just checked.
		//
		poll_fn( |cx|
		{
			let mut ph = self.lock();

			ready!( Pin::new(&mut *ph).poll_ready(cx) )?;

			match evt.take()
			{
				Some(evt) => Pin::new( &mut *ph ).start_send(evt).into() ,
				None      => Ok(()).into()                               ,
			}

		}).await?;


		poll_fn( |cx| Pin::new( &mut *self.lock() ).poll_flush(cx) ).await
	}



	/// Start observing this Pharos object. Like [Observable::observe], but from a shared reference.
	//
	pub fn observe_shared( &self, options: ObserveConfig<Event> ) -> Result< Events<Event>, PharErr >
	{
		self.lock().observe( options )
	}


	// The lock is only held for operations that don't wait, so we spin instead of blocking: on multi
	// threaded wasm the main thread of the browser is not allowed to block, and std's Mutex::lock does
	// when the lock is taken.
	//
	// A panic while the lock is held poisons it. That panic can only come from code of the user that
	// we run: a filter, or Clone or Drop of an event or a filter. Pharos only runs that code at moments
	// where its state is consistent, so we can keep using it.
	//
	fn lock( &self ) -> StdMutexGuard< '_, Pharos<Event> >
	{
		loop
		{
			match self.inner.pharos.try_lock()
			{
				Ok ( guard                       ) => return guard            ,
				Err( TryLockError::Poisoned(err) ) => return err.into_inner() ,
				Err( TryLockError::WouldBlock    ) => std::hint::spin_loop()  ,
			}
		}
	}
}



// Derive would require Event: Clone.
//
impl<Event> Clone for SharedPharos<Event>
{
	fn clone( &self ) -> Self
	{
		Self { inner: self.inner.clone() }
	}
}


impl<Event> Default for SharedPharos<Event>
{
	fn default() -> Self
	{
		Self::new( Pharos::default() )
	}
}


impl<Event> Observable<Event> for SharedPharos<Event>
{
	type Error = PharErr;


	fn observe( &mut self, options: ObserveConfig<Event> ) -> Result< Events<Event>, PharErr >
	{
		self.observe_shared( options )
	}
}
