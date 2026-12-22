package main

import (
	"testing"

	railway "github.com/railwayapp/railway-go-sdk"
)

func TestEnvironments(t *testing.T) {
	for environment, want := range map[string]struct{ branch, origins string }{
		"staging":    {"main", "https://beta.9dev.tech"},
		"production": {"production", "https://9dev.tech,https://9devtech-production.up.railway.app"},
	} {
		t.Run(environment, func(t *testing.T) {
			project := Railway(railway.Context{Environment: environment})
			var graph map[string]any
			for _, resource := range project.Resources {
				if app, ok := resource.(railway.Service); ok {
					graph = app.Graph()
				}
			}
			if graph == nil {
				t.Fatal("expected an app service")
			}
			if branch := graph["source"].(map[string]any)["branch"]; branch != want.branch {
				t.Fatalf("unexpected branch: %v", branch)
			}
			variables := graph["variables"].(map[string]any)
			for name, value := range map[string]string{
				"AUTH_CLIENT_IP_MODE":    "railway",
				"CSRF_ALLOWED_ORIGINS":   want.origins,
				"DEPLOYMENT_ENVIRONMENT": environment,
			} {
				if got := variables[name].(map[string]any)["value"]; got != value {
					t.Fatalf("unexpected %s: %v", name, got)
				}
			}
			database := variables["DATABASE_URL"].(map[string]any)
			if database["type"] != "reference" || database["resource"] != "database.Postgres" {
				t.Fatalf("database URL must reference this environment's database: %v", database)
			}
			// A TCP proxy would let clients forge the address used for login limits.
			if networking, ok := graph["networking"].(map[string]any); ok {
				if proxies, _ := networking["tcpProxies"].(map[string]any); len(proxies) > 0 {
					t.Fatal("the app must be reachable only through the HTTP edge")
				}
			}
		})
	}
}

func TestUnknownEnvironmentRejected(t *testing.T) {
	defer func() {
		if recover() == nil {
			t.Fatal("expected an unknown environment to be rejected")
		}
	}()
	Railway(railway.Context{Environment: "preview"})
}
