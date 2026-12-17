#![ cfg_attr( nightly, feature(doc_cfg)                ) ]
#![ doc = include_str!( "../README.md" )                 ]
#![ doc     ( html_root_url = "https://docs.rs/pharos" ) ]
#![ deny    ( missing_docs                             ) ]
#![ forbid  ( unsafe_code                              ) ]
#![ allow   ( clippy::suspicious_else_formatting       ) ]

#![ warn
(
	missing_debug_implementations ,
	missing_docs                  ,
	nonstandard_style             ,
	rust_2018_idioms              ,
	trivial_casts                 ,
	trivial_numeric_casts         ,
	unused_extern_crates          ,
	unused_qualifications         ,
	single_use_lifetimes          ,
	unreachable_pub               ,
	variant_size_differences      ,
)]

mod error         ;
mod events        ;
mod observable    ;
mod pharos        ;
mod filter        ;
mod shared_pharos ;

pub use
{
	error         :: { ErrorKind, PharErr                 } ,
	events        :: { Events                             } ,
	filter        :: { Filter                             } ,
	observable    :: { Channel, Observable, ObserveConfig } ,
	self::pharos  :: { Pharos                             } ,
	shared_pharos :: { SharedPharos                       } ,
};



mod import
{
	pub(crate) use
	{
		futures :: { lock::Mutex, ready, Sink, Stream } ,

		futures::channel::mpsc::
		{
			self                                      ,
			Receiver          as FutReceiver          ,
			SendError         as FutSendError         ,
			Sender            as FutSender            ,
			UnboundedReceiver as FutUnboundedReceiver ,
			UnboundedSender   as FutUnboundedSender   ,
		},

		std::
		{
			any    :: { type_name                                                         } ,
			error  :: { Error as ErrorTrait                                               } ,
			fmt                                                                             ,
			future :: { poll_fn                                                           } ,
			ops    :: { Deref                                                             } ,
			pin    :: { Pin                                                               } ,
			sync   :: { Arc, Mutex as StdMutex, MutexGuard as StdMutexGuard, TryLockError } ,
			task   :: { Context, Poll                                                     } ,
		},
	};



	#[ cfg( test ) ]
	//
	pub(crate) use
	{
		assert_matches    :: { assert_matches                         } ,
		futures           :: { executor::block_on, SinkExt, StreamExt } ,
		std::sync::atomic :: { AtomicUsize, Ordering                  } ,
	};
}
