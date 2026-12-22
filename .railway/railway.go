package main

import railway "github.com/railwayapp/railway-go-sdk"

// Own only this site's resources, even when the environment contains other partials.
const Partial = "9dev.tech"

const (
	binary = "nine-dev-tech"
	// Keep the app next to its database.
	region = "us-east4-eqdc4a"
)

// Railway defines the app and its database. Railway configuration cannot register
// custom domains; add those with `railway domain`, targeting PORT.
func Railway(ctx railway.Context) railway.Project {
	ctx = railway.NewContext(ctx)
	var branch, origins string
	switch ctx.Environment {
	case "staging":
		branch = "main"
		origins = "https://beta.9dev.tech"
	case "production":
		branch = "production"
		// Remove the generated Railway domain after the DNS switch.
		origins = "https://9dev.tech,https://9devtech-production.up.railway.app"
	default:
		panic("9dev.tech infrastructure supports only staging and production")
	}

	postgres := railway.Postgres("Postgres", map[string]any{"region": region})
	app := railway.ServiceNamed("9dev.tech", railway.ServiceConfig{
		"source": railway.Github("9-Developers/9dev.tech", map[string]any{"branch": branch}),
		"build": map[string]any{
			"builder":      "RAILPACK",
			"buildCommand": "cargo build --release --locked && cp target/release/" + binary + " " + binary,
		},
		"start":              "./" + binary,
		"preDeploy":          "./" + binary + " migrate",
		"healthcheck":        "/health",
		"healthcheckTimeout": 300,
		"replicas":           map[string]any{region: 1},
		"deploy": map[string]any{
			"restartPolicyType":       "ON_FAILURE",
			"restartPolicyMaxRetries": 10,
		},
		"env": map[string]any{
			// Trusts the edge's X-Real-IP, so never add a TCP proxy to this service.
			"AUTH_CLIENT_IP_MODE":         "railway",
			"CSRF_ALLOWED_ORIGINS":        origins,
			"DATABASE_URL":                postgres.Env("DATABASE_URL"),
			"DEPLOYMENT_ENVIRONMENT":      ctx.Environment,
			"HOST":                        "0.0.0.0",
			"PORT":                        "8080",
			"RUST_LOG":                    "info",
			"SQLX_OFFLINE":                "true",
			"OTEL_EXPORTER_OTLP_ENDPOINT": railway.Preserve(),
			"OTEL_EXPORTER_OTLP_HEADERS":  railway.Preserve(),
			"OTEL_EXPORTER_OTLP_PROTOCOL": railway.Preserve(),
			"OTEL_SERVICE_NAME":           railway.Preserve(),
		},
	})
	return railway.ProjectNamed("9dev.tech", []any{postgres, app})
}
