const corsHeaders = {
    "Access-Control-Allow-Origin": "*",
    "Access-Control-Allow-Methods": "GET, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type, User-Agent",
};

export default {
    async fetch(request) {
        if (request.method === "OPTIONS") {
            return new Response(null, { status: 204, headers: corsHeaders });
        }

        const url = new URL(request.url);
        let base, path;

        if (url.pathname === "/newsapi/v2/everything") {
            base = "https://newsapi.org";
            path = "/v2/everything";
        } else {
            base = "https://query1.finance.yahoo.com";
            path = url.pathname.replace(/^\/yahoo/, "");

            if (!path.startsWith("/v8/finance/chart/") && path !== "/v1/finance/search") {
                return new Response("Not found", { status: 404, headers: corsHeaders });
            }
        }

        const response = await fetch(base + path + url.search, {
            headers: { "User-Agent": "Mozilla/5.0" }
        });

        return new Response(response.body, {
            status: response.status,
            headers: { ...corsHeaders, "Content-Type": "application/json" }
        });
    }
};