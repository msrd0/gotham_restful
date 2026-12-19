use gotham_restful::{AuthError, AuthErrorOrOther, IntoResponseError, ResourceError};

#[derive(ResourceError)]
enum Error {
	#[display("I/O Error: {0}")]
	IoError(#[from] std::io::Error),

	#[status(INTERNAL_SERVER_ERROR)]
	#[display("Internal Server Error: {0}")]
	InternalServerError(String)
}

#[allow(deprecated)]
mod resource_error {
	use super::Error;
	use gotham::{hyper::StatusCode, mime::APPLICATION_JSON};
	use gotham_restful::IntoResponseError;

	#[test]
	fn io_error() {
		let err = Error::IoError(std::io::Error::last_os_error());
		let res = err.into_response_error().unwrap();
		assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
		assert_eq!(res.mime(), Some(&APPLICATION_JSON));
	}

	#[test]
	fn internal_server_error() {
		let err = Error::InternalServerError("Brocken".to_owned());
		assert_eq!(&format!("{err}"), "Internal Server Error: Brocken");

		let res = err.into_response_error().unwrap();
		assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
		assert_eq!(res.mime(), None); // TODO shouldn't this be a json error message?
	}
}

#[derive(Debug, Clone, ResourceError)]
enum CustomError {
	#[status(BAD_REQUEST)]
	#[display("bad request")]
	BadRequest
}

#[test]
fn auth_error_or_other_delegates_to_resource_error() {
	let err = AuthErrorOrOther::Other(CustomError::BadRequest);
	let res = err.into_response_error().unwrap();
	assert_eq!(res.status(), gotham::hyper::StatusCode::BAD_REQUEST);

	let err: AuthErrorOrOther<CustomError> = AuthError::new("nope").into();
	let res = err.into_response_error().unwrap();
	assert_eq!(res.status(), gotham::hyper::StatusCode::FORBIDDEN);
}
