package main

import (
	laravel "go.laravel.com"

	"shop/bootstrap"
)

func main() {
	laravel.Run(bootstrap.Options())
}
