// The Forge is Halogen's reference application in Go: a software magazine
// and its community, on the same domain and seed as its Rust edition, which
// the HTTP cases of conformance/http run against.
package main

import (
	laravel "go.laravel.com"

	"demo/bootstrap"
)

func main() {
	laravel.Run(bootstrap.Options())
}
