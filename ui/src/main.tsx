import React from "react";
import ReactDOM from "react-dom/client";
import { QueryCache, QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { toast } from "./lib/toast";
import "./styles.css";
import { App } from "./App";

// Lỗi khi tải dữ liệu phải hiện ra, không để giao diện trống mà không báo gì.
const qc = new QueryClient({
  queryCache: new QueryCache({
    onError: (err, query) => {
      if (query.queryKey[0] === "scanApps") return;
      toast.error(`${String(query.queryKey[0])}: ${String(err)}`);
    },
  }),
  defaultOptions: { queries: { retry: 3, retryDelay: (n) => Math.min(500 * 2 ** n, 4000), refetchOnWindowFocus: false, staleTime: 1000 } },
});

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <QueryClientProvider client={qc}>
      <App />
    </QueryClientProvider>
  </React.StrictMode>,
);
