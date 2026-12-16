//go:build !halogen_dev_mcp

package console

import laravel "go.laravel.com"

func developmentCommands() []laravel.Command { return nil }
