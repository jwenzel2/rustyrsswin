import { AppStateProvider } from "./hooks/useAppState";
import { AppLayout } from "./components/layout/AppLayout";

function App() {
  return (
    <AppStateProvider>
      <AppLayout />
    </AppStateProvider>
  );
}

export default App;
