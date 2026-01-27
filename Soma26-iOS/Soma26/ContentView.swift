import SwiftUI

struct ContentView: View {
    private let player = SomaPlayer()

    var body: some View {
        VStack {
            Button("Play Focus") {
                do {
                     try player.playDefaultFocus()
                 } catch {
                    print("Error: \(error)")
                 }
             }

             Button("Stop") {
                 player.stop()
             }
         }
     }
}

#Preview {
    ContentView()
}
